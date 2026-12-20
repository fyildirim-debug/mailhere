//! Hesap başına JMAP eşitleme görevleri.
//!
//! Her JMAP hesabı için iki görev çalışır: sunucu işlemlerini ve eşitlemeyi
//! sırayla yürüten komut görevi ve durum değişikliği akışını (EventSource)
//! dinleyen görev. Akış yokken ya da koptuğunda iki dakikada bir yoklanır.
//! Bağlantı koparsa üstel bekleme ile yeniden denenir.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use mh_core::{
    Account, AccountId, AccountKind, AppError, AppResult, ErrorCode, MailboxRole, MessageId,
    Millis, MoveTarget, SyncState, SyncStatus,
};
use mh_store::{Action, NewMessage, Store};
use mh_sync::{EventSink, SecretStore};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio::task::JoinHandle;
use tokio::time::{timeout, Instant};

use crate::client::Client;
use crate::error::{JmapError, JmapResult};
use crate::{is_syncable, ops, push, send, sync};

/// Zamanlamalar (testlerde kısaltılabilir).
#[derive(Debug, Clone, Copy)]
pub struct Timing {
    /// Durum akışı yokken yoklama aralığı.
    pub poll: Duration,
    /// Akış çalışsa da düzenli eşitleme (sessizce kopan akışın güvenlik ağı).
    pub periodic: Duration,
    /// Sunucudan istenen canlılık sinyali aralığı (saniye).
    pub ping_secs: u32,
    pub min_backoff: Duration,
    pub max_backoff: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            poll: Duration::from_secs(120),
            periodic: Duration::from_secs(5 * 60),
            ping_secs: 60,
            min_backoff: Duration::from_secs(2),
            max_backoff: Duration::from_secs(300),
        }
    }
}

const ACTION_TIMEOUT: Duration = Duration::from_secs(120);
const SYNC_TIMEOUT: Duration = Duration::from_secs(20 * 60);
const BODY_TIMEOUT: Duration = Duration::from_secs(90);
/// Önizlemesi okunmaz çıkan yeni postanın gövdesi bildirimden önce en çok bu
/// kadar beklenir ("posta hızlı gelir": bildirim gövde yüzünden gecikmez).
const BLIND_WAIT: Duration = Duration::from_secs(4);
/// "Daha eski postalar" isteğinin (kutu başına bir parti) süre sınırı.
const OLDER_TIMEOUT: Duration = Duration::from_secs(10 * 60);
/// Kalıcı silme ve kutu boşaltma binlerce postayı parça parça siler.
const PURGE_TIMEOUT: Duration = Duration::from_secs(10 * 60);
/// Tek kuyruk kaydına yazılan en fazla posta kimliği.
const PURGE_CHUNK: usize = 500;
/// Kutu boşaltılırken son eşitlemeden beri bundan çok posta değiştiyse
/// sunucudaki tarama yapılmaz (yalnız yerelde bilinenler silinir).
const SWEEP_MAX_CHANGES: usize = 5000;

/// Taşıma hedefi.
enum Dest {
    /// Yerelde bilinen kutu (JMAP kutu kimliği).
    Path(String),
    /// Sunucuda henüz olmayabilir; gerekirse oluşturulur.
    Role(MailboxRole),
}

enum Command {
    /// Artımlı eşitleme.
    Sync,
    /// Baştan eşitleme: izlenen kutular değişti (klasör gösterildi ya da
    /// gizlendi, rol atandı ya da sıfırlandı). Sırayla çalışır; araya giren
    /// bir eşitleme durumu ezemez.
    Resync,
    Flags {
        /// Yerel kimlikler: sunucu onayından sonra yerel değer yeniden yazılır.
        ids: Vec<MessageId>,
        jmap_ids: Vec<String>,
        unread: Option<bool>,
        starred: Option<bool>,
    },
    Move {
        /// (sunucu kimliği, kaynak kutu kimliği)
        items: Vec<(String, Option<String>)>,
        dest: Dest,
    },
    /// Yerelde kaydedilmiş taslağı sunucuya ekler ve önceki sürümleri siler.
    Draft {
        /// Yerel taslak kimliği (yerine yazmada korunur).
        id: MessageId,
        raw: Vec<u8>,
        /// Silinecek önceki sürümlerin sunucu kimlikleri.
        remove: Vec<String>,
    },
    /// Postaları sunucudan siler (taslak silme).
    Destroy { jmap_ids: Vec<String> },
    /// Kalıcı kuyruktaki (`mh_store::Action`) işlemleri, kimliği `upto`ya
    /// kadar olanları uygular: kalıcı silme ve kutu boşaltma. Uygulama
    /// kapanıp açılsa da kaybolmazlar; sıra, aynı anda bekleyen taşımalarla
    /// korunur (önce yazılan taşıma önce uygulanır).
    Actions { upto: i64 },
}

impl Command {
    fn is_action(&self) -> bool {
        !matches!(self, Self::Sync)
    }
}

/// Komutu bekleyenlere ekler; eşitleme istekleri (`Sync`, `Resync`) zaten
/// bekliyorsa yinelenmez (bağlantı kopukken biriken istekler tek eşitleme olsun).
fn enqueue(pending: &mut VecDeque<Command>, c: Command) {
    let dup = match c {
        Command::Sync => pending
            .iter()
            .any(|p| matches!(p, Command::Sync | Command::Resync)),
        Command::Resync => pending.iter().any(|p| matches!(p, Command::Resync)),
        _ => false,
    };
    if !dup {
        pending.push_back(c);
    }
}

/// Yeniden bağlanma beklemesine %0–25 rastgele pay ekler: ağ geri gelince
/// hesapların komut ve durum akışı bağlantıları aynı anda yüklenmesin.
/// Kaynak saatin nanosaniyesidir; `max` aşılmaz.
fn jittered(backoff: Duration, max: Duration) -> Duration {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    let extra = backoff.as_millis() as u64 * u64::from(nanos % 256) / 1024;
    (backoff + Duration::from_millis(extra)).min(max)
}

/// Sıradaki komut: önce sunucu işlemleri (yerel değişiklik eşitlemeyle
/// ezilmesin); yinelenen eşitleme istekleri birleştirilir.
fn next_command(pending: &mut VecDeque<Command>) -> Option<Command> {
    let idx = pending.iter().position(Command::is_action).unwrap_or(0);
    let cmd = pending.remove(idx)?;
    match cmd {
        Command::Sync => pending.retain(Command::is_action),
        // Baştan eşitleme bekleyen eşitlemeleri de kapsar.
        Command::Resync => pending.retain(|c| !matches!(c, Command::Sync | Command::Resync)),
        _ => {}
    }
    Some(cmd)
}

fn not_found() -> AppError {
    AppError::new(
        ErrorCode::NotFound,
        "Posta bulunamadı; silinmiş ya da taşınmış olabilir.",
    )
}

struct Shared {
    store: Arc<Store>,
    secrets: Arc<dyn SecretStore>,
    sink: Arc<dyn EventSink>,
    /// Hesap başına açık oturum (komut, akış ve gövde indirme paylaşır).
    clients: Mutex<HashMap<AccountId, Arc<Client>>>,
    timing: Timing,
}

impl Shared {
    fn clients(&self) -> std::sync::MutexGuard<'_, HashMap<AccountId, Arc<Client>>> {
        self.clients.lock().unwrap_or_else(|e| e.into_inner())
    }

    async fn client(&self, account: &Account) -> JmapResult<Arc<Client>> {
        let cached = self
            .clients()
            .get(&account.id)
            .filter(|c| !c.is_stale())
            .cloned();
        if let Some(c) = cached {
            return Ok(c);
        }
        let c = Arc::new(crate::connect(&self.store, &self.secrets, account).await?);
        self.clients().insert(account.id.clone(), c.clone());
        Ok(c)
    }

    fn forget(&self, account_id: &str) {
        self.clients().remove(account_id);
    }

    fn changed(&self, mut mailboxes: Vec<String>) {
        mailboxes.sort();
        mailboxes.dedup();
        if !mailboxes.is_empty() {
            self.sink.changed(mailboxes);
        }
    }
}

struct Ctx {
    account: Account,
    shared: Arc<Shared>,
    /// Durum akışı bağlı mı (bağlı değilse yoklanır)?
    push_ok: AtomicBool,
    /// Son bildirilen durum "çevrimiçi" mi (gereksiz olay gönderilmesin)?
    online: AtomicBool,
}

impl Ctx {
    fn status(&self, state: SyncState) {
        let online = state == SyncState::Online;
        if online && self.online.swap(true, Ordering::SeqCst) {
            return;
        }
        if !online {
            self.online.store(false, Ordering::SeqCst);
        }
        self.shared.sink.sync_status(SyncStatus {
            account_id: self.account.id.clone(),
            state,
        });
    }

    fn emit_new(&self, ids: &[MessageId]) {
        if ids.is_empty() {
            return;
        }
        match self.shared.store.summaries(ids) {
            Ok(list) if !list.is_empty() => self.shared.sink.new_mail(&self.account, list),
            Ok(_) => {}
            Err(e) => tracing::warn!(error = %e, "yeni posta özetleri okunamadı"),
        }
    }
}

struct Handle {
    tx: UnboundedSender<Command>,
    tasks: Vec<JoinHandle<()>>,
}

/// Tüm JMAP hesaplarının eşitlemesini yönetir.
pub struct JmapManager {
    shared: Arc<Shared>,
    rt: tokio::runtime::Handle,
    accounts: Mutex<HashMap<AccountId, Handle>>,
}

impl JmapManager {
    pub fn new(
        store: Arc<Store>,
        secrets: Arc<dyn SecretStore>,
        sink: Arc<dyn EventSink>,
        rt: tokio::runtime::Handle,
    ) -> Self {
        Self::with_timing(store, secrets, sink, rt, Timing::default())
    }

    pub fn with_timing(
        store: Arc<Store>,
        secrets: Arc<dyn SecretStore>,
        sink: Arc<dyn EventSink>,
        rt: tokio::runtime::Handle,
        timing: Timing,
    ) -> Self {
        Self {
            shared: Arc::new(Shared {
                store,
                secrets,
                sink,
                clients: Mutex::default(),
                timing,
            }),
            rt,
            accounts: Mutex::default(),
        }
    }

    fn handles(&self) -> std::sync::MutexGuard<'_, HashMap<AccountId, Handle>> {
        self.accounts.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Kayıtlı tüm JMAP hesaplarını başlatır.
    pub fn start_all(&self) -> AppResult<()> {
        for a in self.shared.store.accounts()? {
            if a.kind == AccountKind::Jmap {
                self.start(a);
            }
        }
        Ok(())
    }

    /// Hesabın eşitleme görevlerini başlatır (zaten çalışıyorsa yeniden).
    /// Tanıtım hesabı ağa çıkmaz; yalnız "çevrimiçi" bildirilir.
    pub fn start(&self, account: Account) {
        self.stop(&account.id);
        if !is_syncable(&account) {
            self.shared.sink.sync_status(SyncStatus {
                account_id: account.id.clone(),
                state: SyncState::Online,
            });
            return;
        }
        let (tx, rx) = unbounded_channel();
        let ctx = Arc::new(Ctx {
            account: account.clone(),
            shared: self.shared.clone(),
            push_ok: AtomicBool::new(false),
            online: AtomicBool::new(false),
        });
        let tasks = vec![
            self.rt.spawn(account_loop(ctx.clone(), rx)),
            self.rt.spawn(push_loop(ctx, tx.clone())),
        ];
        self.handles().insert(account.id, Handle { tx, tasks });
    }

    /// Oturum adresi `host` sunucusunda olan JMAP hesaplarını yeniden başlatır
    /// (sertifika onaylandıktan sonra). Yeniden başlatılan hesap sayısını döner.
    pub fn restart_host(&self, host: &str) -> AppResult<usize> {
        let host = host.trim().trim_end_matches('.');
        let mut n = 0;
        for a in self.shared.store.accounts()? {
            if a.kind == AccountKind::Jmap && endpoint(&a).0.eq_ignore_ascii_case(host) {
                self.start(a);
                n += 1;
            }
        }
        Ok(n)
    }

    /// Hesabın görevlerini durdurur.
    pub fn stop(&self, account_id: &str) {
        if let Some(h) = self.handles().remove(account_id) {
            for t in h.tasks {
                t.abort();
            }
        }
        self.shared.forget(account_id);
    }

    /// Hesap için çalışan görev var mı?
    pub fn is_running(&self, account_id: &str) -> bool {
        self.handles().contains_key(account_id)
    }

    fn send(&self, account_id: &str, cmd: Command) -> bool {
        self.handles()
            .get(account_id)
            .is_some_and(|h| h.tx.send(cmd).is_ok())
    }

    /// Hesabı hemen baştan eşitler (kutular yeniden alınır, izlenen kutular
    /// yeniden sorgulanır, artık izlenmeyen kutulardaki postalar yerelden
    /// kalkar). Hesap çalışmıyorsa `false`.
    pub fn resync(&self, account_id: &str) -> bool {
        self.send(account_id, Command::Resync)
    }

    /// Tek hesabı hemen eşitler (sunucu itmesi "değişti" dedi). Hesap
    /// çalışmıyorsa `false`.
    pub fn sync_account(&self, account_id: &str) -> bool {
        self.send(account_id, Command::Sync)
    }

    /// Hesabın oturumunda tek yöntem çağırır ve yanıtın bağımsız
    /// değişkenlerini döner. Hesaba değil oturuma bağlı çekirdek yöntemleri
    /// (`PushSubscription/get`, `PushSubscription/set`) içindir; oturum
    /// eşitlemeyle paylaşılır.
    pub async fn session_call(
        &self,
        account: &Account,
        method: &str,
        args: serde_json::Value,
    ) -> AppResult<serde_json::Value> {
        let client = self.shared.client(account).await.map_err(|e| e.to_app())?;
        client.call(method, args).await.map_err(|e| e.to_app())
    }

    /// Tüm JMAP hesaplarını hemen eşitler.
    pub fn sync_now(&self) {
        for h in self.handles().values() {
            let _ = h.tx.send(Command::Sync);
        }
    }

    /// Bayrakları önce yerelde değiştirir, sonra sunucuya iletir. Etkilenen
    /// kutuları döner.
    pub fn set_flags(
        &self,
        ids: &[MessageId],
        unread: Option<bool>,
        starred: Option<bool>,
    ) -> AppResult<Vec<String>> {
        let store = &self.shared.store;
        let locations = store.jmap_locations(ids)?;
        let touched = store.set_flags(ids, unread, starred)?;
        let mut groups: HashMap<String, (Vec<MessageId>, Vec<String>)> = HashMap::new();
        for loc in locations {
            let g = groups.entry(loc.account_id).or_default();
            g.0.push(loc.id);
            if let Some(j) = loc.jmap_id {
                g.1.push(j);
            }
        }
        for (account, (ids, jmap_ids)) in groups {
            if !jmap_ids.is_empty() {
                self.send(
                    &account,
                    Command::Flags {
                        ids,
                        jmap_ids,
                        unread,
                        starred,
                    },
                );
            }
        }
        Ok(touched)
    }

    /// Postaları önce yerelde taşır, sonra sunucuya iletir. Hedef rolde kutu
    /// yerelde yoksa (sunucuda ilk kez oluşturulacak) yerel taşıma eşitlemeye
    /// kalır.
    pub fn move_messages(&self, ids: &[MessageId], target: MoveTarget) -> AppResult<Vec<String>> {
        let role = match target {
            MoveTarget::Inbox => MailboxRole::Inbox,
            MoveTarget::Archive => MailboxRole::Archive,
            MoveTarget::Trash => MailboxRole::Trash,
        };
        let store = &self.shared.store;
        let mut groups: HashMap<String, Vec<mh_store::JmapLocation>> = HashMap::new();
        for loc in store.jmap_locations(ids)? {
            groups.entry(loc.account_id.clone()).or_default().push(loc);
        }
        let mut touched = Vec::new();
        for (account, list) in groups {
            let dest = store.mailbox_by_role(&account, role)?;
            let items: Vec<(String, Option<String>)> = list
                .iter()
                .filter(|l| {
                    dest.as_ref()
                        .is_none_or(|d| d.mailbox.path != l.mailbox_path)
                })
                .filter_map(|l| Some((l.jmap_id.clone()?, Some(l.mailbox_path.clone()))))
                .collect();
            let local: Vec<MessageId> = list.iter().map(|l| l.id).collect();
            let dest = match dest {
                Some(d) => {
                    // JMAP sunucu yerini kendisi izler (jmap_messages); IMAP'in
                    // onay bekleyen taşıma sütunları kullanılmaz.
                    touched.extend(store.move_local_untracked(&local, &d.mailbox.id)?);
                    Dest::Path(d.mailbox.path)
                }
                None => Dest::Role(role),
            };
            if !items.is_empty() {
                self.send(&account, Command::Move { items, dest });
            }
        }
        touched.sort();
        touched.dedup();
        Ok(touched)
    }

    /// Postaları `mailbox_id` klasörüne taşır (kurallar için): önce yerelde,
    /// sonra sunucuda. Klasörün hesabında olmayan postalara dokunulmaz.
    /// Etkilenen kutuları döner.
    pub fn move_to_mailbox(&self, ids: &[MessageId], mailbox_id: &str) -> AppResult<Vec<String>> {
        let store = &self.shared.store;
        let dest = store.mailbox(mailbox_id)?.ok_or_else(|| {
            AppError::new(
                ErrorCode::NotFound,
                "Taşınacak klasör bulunamadı; silinmiş olabilir.",
            )
        })?;
        let list: Vec<mh_store::JmapLocation> = store
            .jmap_locations(ids)?
            .into_iter()
            .filter(|l| l.account_id == dest.mailbox.account_id)
            .collect();
        if list.is_empty() {
            return Ok(Vec::new());
        }
        let items: Vec<(String, Option<String>)> = list
            .iter()
            .filter(|l| l.mailbox_path != dest.mailbox.path)
            .filter_map(|l| Some((l.jmap_id.clone()?, Some(l.mailbox_path.clone()))))
            .collect();
        let local: Vec<MessageId> = list.iter().map(|l| l.id).collect();
        let mut touched = store.move_local_untracked(&local, &dest.mailbox.id)?;
        if !items.is_empty() {
            self.send(
                &dest.mailbox.account_id,
                Command::Move {
                    items,
                    dest: Dest::Path(dest.mailbox.path),
                },
            );
        }
        touched.sort();
        touched.dedup();
        Ok(touched)
    }

    /// Yalnız başlığı eşitlenmiş postanın gövdesini indirir.
    pub async fn fetch_body(&self, id: MessageId) -> AppResult<()> {
        let store = &self.shared.store;
        let loc = store
            .jmap_locations(&[id])?
            .into_iter()
            .next()
            .ok_or_else(not_found)?;
        if loc.has_raw {
            return Ok(());
        }
        let account = store
            .account(&loc.account_id)?
            .ok_or_else(|| AppError::new(ErrorCode::NotFound, "Postanın hesabı bulunamadı."))?;
        if !is_syncable(&account) {
            return Err(AppError::new(
                ErrorCode::NotFound,
                "Bu postanın içeriği yerelde yok.",
            ));
        }
        let jmap_id = loc.jmap_id.ok_or_else(|| {
            AppError::new(
                ErrorCode::Network,
                "Posta henüz sunucuyla eşitlenmedi. Birazdan yeniden dene.",
            )
        })?;
        let work = async {
            let client = self.shared.client(&account).await?;
            sync::fetch_body(&client, store, id, &jmap_id, loc.blob_id.as_deref()).await
        };
        let res = match timeout(BODY_TIMEOUT, work).await {
            Ok(r) => r,
            Err(_) => Err(JmapError::Timeout),
        };
        res.map_err(|e| {
            if e.is_connection() || matches!(e, JmapError::Auth) {
                self.shared.forget(&account.id);
            }
            e.to_app()
        })
    }

    /// Taslağı kaydeder: yerelde hemen yazılır (`replace` bir taslaksa onun
    /// yerine, aynı hesapta aynı kimlikle), sunucuya ekleme ve önceki sürümün
    /// silinmesi hesabın komut kuyruğunda yapılır (çevrimdışıyken de kayıt
    /// kaybolmaz). Sunucuda Taslaklar kutusuna `$draft` ile eklenir. Tanıtım
    /// hesabında yalnız yereldir. (taslak kimliği, etkilenen kutular) döner;
    /// `SyncManager::save_draft` ile aynı biçimdedir.
    pub fn save_draft(
        &self,
        account_id: &str,
        raw: Vec<u8>,
        replace: Option<MessageId>,
        now: Millis,
    ) -> AppResult<(MessageId, Vec<String>)> {
        let store = &self.shared.store;
        let account = store
            .account(account_id)?
            .ok_or_else(|| AppError::new(ErrorCode::NotFound, "Hesap bulunamadı."))?;
        let previous = match replace {
            Some(id) => store
                .jmap_locations(&[id])?
                .into_iter()
                .next()
                .filter(|l| l.role == MailboxRole::Drafts),
            None => None,
        };
        let dest = match store.mailbox_by_role(&account.id, MailboxRole::Drafts)? {
            Some(m) => m.mailbox.id,
            None => store.upsert_mailbox(
                &account.id,
                "Drafts",
                "Drafts",
                MailboxRole::Drafts,
                None,
                false,
            )?,
        };
        let mut m = NewMessage::from_raw(raw.clone(), false, &account.id, &dest, now)
            .ok_or_else(|| AppError::new(ErrorCode::Internal, "Taslak oluşturulamadı."))?;
        m.unread = false;
        let put = store.put_draft(&m, replace)?;
        let mut touched = vec![dest];
        let mut remove = Vec::new();
        if let Some(prev) = previous {
            if !touched.contains(&prev.mailbox_id) {
                touched.push(prev.mailbox_id.clone());
            }
            if let Some(j) = prev.jmap_id {
                if prev.account_id == account.id {
                    remove.push(j);
                } else {
                    // Gönderen hesap değişti: eski hesabın sunucu kopyası da kalkar.
                    self.send(&prev.account_id, Command::Destroy { jmap_ids: vec![j] });
                }
            }
        }
        if is_syncable(&account) {
            self.send(
                &account.id,
                Command::Draft {
                    id: put.id,
                    raw,
                    remove,
                },
            );
        }
        Ok((put.id, touched))
    }

    /// Taslağı yerelden hemen siler, sunucudan silinmesini kuyruğa alır.
    /// Taslak olmayan posta silinmez (`Invalid`); zaten yoksa sessizce geçer.
    /// Etkilenen kutuları döner; `SyncManager::delete_draft` ile aynı biçimdedir.
    pub fn delete_draft(&self, id: MessageId) -> AppResult<Vec<String>> {
        let store = &self.shared.store;
        let jmap_id = store
            .jmap_locations(&[id])?
            .into_iter()
            .next()
            .and_then(|l| l.jmap_id);
        let Some(taken) = store.take_draft(id)? else {
            return Ok(Vec::new());
        };
        if let Some(j) = jmap_id {
            self.send(&taken.account_id, Command::Destroy { jmap_ids: vec![j] });
        }
        Ok(vec![taken.mailbox_id])
    }

    /// Postaları **kalıcı** siler: yerelden hemen, sunucudan kalıcı kuyruk
    /// üzerinden (çevrimdışıyken ve uygulama yeniden açılınca da kaybolmaz).
    /// Yalnız Çöp ya da İstenmeyen kutusunda görünen postalar silinir: başka
    /// kutuda bir posta varsa hiçbirine dokunulmaz (`Invalid`). Artık var
    /// olmayan kimlikler sessizce atlanır. Etkilenen kutuları döner.
    ///
    /// Sunucuda posta yalnız Çöp / İstenmeyen kutularından çıkarılır
    /// ([`ops::purge_emails`]): başka bir kutuda da duruyorsa oradaki kopya
    /// kalır.
    pub fn purge_messages(&self, ids: &[MessageId]) -> AppResult<Vec<String>> {
        let store = &self.shared.store;
        let locations = store.jmap_locations(ids)?;
        if locations.iter().any(|l| !is_purgeable(l.role)) {
            return Err(not_purgeable());
        }
        let mut groups: HashMap<String, Vec<mh_store::JmapLocation>> = HashMap::new();
        for loc in locations {
            groups.entry(loc.account_id.clone()).or_default().push(loc);
        }
        let mut touched = Vec::new();
        for (account, list) in groups {
            let jmap_ids: Vec<String> = list.iter().filter_map(|l| l.jmap_id.clone()).collect();
            // Önce kuyruk, sonra yerel silme: araya hata girerse posta yerelde
            // kalır (listeden kalkıp sunucuda kalan postadan iyidir).
            let mut last = None;
            if self.syncable(&account)? {
                for chunk in jmap_ids.chunks(PURGE_CHUNK) {
                    let action = Action::Purge {
                        ids: chunk.to_vec(),
                    };
                    last = store
                        .action_push(&account, &action, None, now_ms())?
                        .or(last);
                }
            }
            let local: Vec<MessageId> = list.iter().map(|l| l.id).collect();
            store.delete_messages(&local)?;
            if let Some(upto) = last {
                self.send(&account, Command::Actions { upto });
            }
            touched.extend(list.into_iter().map(|l| l.mailbox_id));
        }
        touched.sort();
        touched.dedup();
        Ok(touched)
    }

    /// Çöp ya da İstenmeyen kutusunu boşaltır: yerelde görünen tüm postalar
    /// kalıcı silinir ve sunucuda kutunun yerelde hiç indirilmemiş eski
    /// postaları da silinmek üzere kuyruğa yazılır. Son eşitlemeden sonra
    /// gelen ya da değişen (kullanıcının bu hâliyle görmediği) postaya
    /// dokunulmaz. Başka roldeki kutu reddedilir (`Invalid`). (yerelden
    /// silinen posta sayısı, etkilenen kutular) döner.
    pub fn empty_mailbox(&self, mailbox_id: &str) -> AppResult<(u32, Vec<String>)> {
        let store = &self.shared.store;
        let info = store.mailbox(mailbox_id)?.ok_or_else(|| {
            AppError::new(
                ErrorCode::NotFound,
                "Klasör bulunamadı; sunucuda silinmiş ya da yeniden adlandırılmış olabilir.",
            )
        })?;
        if !is_purgeable(info.mailbox.role) {
            return Err(not_purgeable());
        }
        let account = info.mailbox.account_id.clone();
        // Durum yerel silmeden önce okunur: kullanıcının gördüğü kutu budur.
        let since = store.jmap_account_state(&account)?.email_state;
        let ids = store.message_ids_in(mailbox_id)?;
        let mut touched = self.purge_messages(&ids)?;
        if self.syncable(&account)? && since.is_some() {
            let action = Action::Empty {
                path: info.mailbox.path.clone(),
                upto: 0,
                uidvalidity: None,
                since,
            };
            if let Some(upto) = store.action_push(&account, &action, None, now_ms())? {
                self.send(&account, Command::Actions { upto });
            }
            if !touched.iter().any(|t| t == mailbox_id) {
                touched.push(mailbox_id.to_owned());
            }
        }
        Ok((ids.len() as u32, touched))
    }

    /// Kutunun bir sonraki eski partisini indirir (`messages_older`;
    /// [`sync::fetch_older`]). İzlenmeyen kutuda (gizli klasör), tanıtım
    /// hesabında ve başına ulaşılmış kutuda sunucuya gidilmez. Bağlantı
    /// kurulamazsa `Network`.
    pub async fn fetch_older(&self, mailbox_id: &str) -> AppResult<sync::OlderOutcome> {
        let store = &self.shared.store;
        let info = store.mailbox(mailbox_id)?.ok_or_else(|| {
            AppError::new(
                ErrorCode::NotFound,
                "Klasör bulunamadı; sunucuda silinmiş ya da yeniden adlandırılmış olabilir.",
            )
        })?;
        if info.older_done || !sync::tracked(info.mailbox.role, info.mailbox.hidden) {
            return Ok(sync::OlderOutcome::default());
        }
        let Some(account) = store.account(&info.mailbox.account_id)?.filter(is_syncable) else {
            return Ok(sync::OlderOutcome::default());
        };
        // Kutu henüz hiç eşitlenmedi: önce olağan eşitleme kursun.
        if store.jmap_account_state(&account.id)?.email_state.is_none() {
            self.sync_account(&account.id);
            return Ok(sync::OlderOutcome {
                fetched: 0,
                more: true,
                changed: Vec::new(),
            });
        }
        // Kalıcı silinmesi sırada bekleyen postalar yeniden indirilmez; kutu
        // boşaltılıyorsa hiçbir şey indirilmez.
        let mut skip: HashSet<String> = HashSet::new();
        for a in store.actions(&account.id)? {
            match a.action {
                Action::Purge { ids } => skip.extend(ids),
                Action::Empty { path, .. } if path == info.mailbox.path => {
                    return Ok(sync::OlderOutcome::default())
                }
                _ => {}
            }
        }
        let work = async {
            let client = self.shared.client(&account).await?;
            sync::fetch_older(
                &client,
                store,
                &account.id,
                &info.mailbox.id,
                &info.mailbox.path,
                info.mailbox.total as usize,
                &skip,
            )
            .await
        };
        let res = match timeout(OLDER_TIMEOUT, work).await {
            Ok(r) => r,
            Err(_) => Err(JmapError::Timeout),
        };
        res.map_err(|e| {
            if e.is_connection() || matches!(e, JmapError::Auth) {
                self.shared.forget(&account.id);
            }
            e.to_app()
        })
    }

    /// Hesap gerçek bir JMAP sunucusuyla mı eşitleniyor?
    fn syncable(&self, account_id: &str) -> AppResult<bool> {
        Ok(self
            .shared
            .store
            .account(account_id)?
            .is_some_and(|a| is_syncable(&a)))
    }
}

/// Kalıcı silme yalnız Çöp ve İstenmeyen kutularında yapılır.
fn is_purgeable(role: MailboxRole) -> bool {
    matches!(role, MailboxRole::Trash | MailboxRole::Junk)
}

fn not_purgeable() -> AppError {
    AppError::new(
        ErrorCode::Invalid,
        "Yalnız Çöp ya da İstenmeyen kutusundaki postalar kalıcı silinebilir. Postayı önce Çöp'e taşı.",
    )
}

fn now_ms() -> Millis {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as Millis)
        .unwrap_or(0)
}

/// Hesabın JMAP sunucusu ve kapısı (oturum adresinden).
fn endpoint(account: &Account) -> (String, u16) {
    account
        .jmap_url
        .as_deref()
        .and_then(|u| reqwest::Url::parse(u).ok())
        .and_then(|u| {
            Some((
                u.host_str()?.to_ascii_lowercase(),
                u.port_or_known_default()?,
            ))
        })
        .unwrap_or_default()
}

// ------------------------------------------------------------ komut görevi

async fn account_loop(ctx: Arc<Ctx>, mut rx: UnboundedReceiver<Command>) {
    let timing = ctx.shared.timing;
    let mut pending: VecDeque<Command> = VecDeque::from([Command::Sync]);
    let mut backoff = timing.min_backoff;
    loop {
        let err = match run_session(&ctx, &mut rx, &mut pending, &mut backoff).await {
            Ok(()) => return,
            Err(e) => e,
        };
        ctx.shared.forget(&ctx.account.id);
        let app = err.to_app();
        tracing::warn!(account = %ctx.account.id, error = %err, "JMAP eşitlemesi kesildi");
        // Güvenilmeyen sertifika: kullanıcı onaylayana ya da elle eşitleyene
        // kadar yeniden denenmez.
        let wait_user = app.code == ErrorCode::Untrusted;
        ctx.status(match app.code {
            ErrorCode::Network => SyncState::Offline,
            ErrorCode::Untrusted => {
                let (host, port) = endpoint(&ctx.account);
                SyncState::Untrusted { host, port }
            }
            _ => SyncState::Error {
                message: app.message,
            },
        });
        let wait = if wait_user {
            Duration::from_secs(365 * 24 * 3600)
        } else {
            jittered(backoff, timing.max_backoff)
        };
        let sleep = tokio::time::sleep(wait);
        tokio::pin!(sleep);
        loop {
            tokio::select! {
                _ = &mut sleep => break,
                cmd = rx.recv() => match cmd {
                    None => return,
                    Some(Command::Sync) => break,
                    Some(c) => enqueue(&mut pending, c),
                },
            }
        }
        if !pending.iter().any(|c| matches!(c, Command::Sync)) {
            pending.push_front(Command::Sync);
        }
        backoff = (backoff * 2).min(timing.max_backoff);
    }
}

async fn run_session(
    ctx: &Ctx,
    rx: &mut UnboundedReceiver<Command>,
    pending: &mut VecDeque<Command>,
    backoff: &mut Duration,
) -> JmapResult<()> {
    let timing = ctx.shared.timing;
    let mut client = ctx.shared.client(&ctx.account).await?;
    *backoff = timing.min_backoff;
    // Önceki çalışmadan kalan kalıcı işlemler (kalıcı silme, kutu boşaltma):
    // bu oturumda sıraya girmiş bir uygulama isteği yoksa şimdi girer.
    if !pending.iter().any(|c| matches!(c, Command::Actions { .. }))
        && ctx.shared.store.action_head(&ctx.account.id)?.is_some()
    {
        pending.push_back(Command::Actions { upto: i64::MAX });
    }
    let mut poll = tokio::time::interval_at(Instant::now() + timing.poll, timing.poll);
    poll.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut periodic = tokio::time::interval_at(Instant::now() + timing.periodic, timing.periodic);
    periodic.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        while let Ok(c) = rx.try_recv() {
            enqueue(pending, c);
        }
        while let Some(cmd) = next_command(pending) {
            if client.is_stale() {
                ctx.shared.forget(&ctx.account.id);
                client = ctx.shared.client(&ctx.account).await?;
            }
            let limit = match cmd {
                Command::Actions { .. } => PURGE_TIMEOUT,
                ref c if c.is_action() => ACTION_TIMEOUT,
                _ => SYNC_TIMEOUT,
            };
            let res = match timeout(limit, execute(ctx, &client, &cmd)).await {
                Ok(r) => r,
                Err(_) => Err(JmapError::Timeout),
            };
            if let Err(e) = res {
                if e.is_connection() || matches!(e, JmapError::Auth) {
                    pending.push_front(cmd);
                    return Err(e);
                }
                tracing::warn!(account = %ctx.account.id, error = %e, "JMAP işlemi başarısız");
                ctx.status(SyncState::Error {
                    message: e.to_app().message,
                });
            }
            while let Ok(c) = rx.try_recv() {
                enqueue(pending, c);
            }
        }
        tokio::select! {
            cmd = rx.recv() => match cmd {
                None => return Ok(()),
                Some(c) => enqueue(pending, c),
            },
            _ = poll.tick() => {
                if !ctx.push_ok.load(Ordering::SeqCst) {
                    enqueue(pending, Command::Sync);
                }
            }
            _ = periodic.tick() => enqueue(pending, Command::Sync),
        }
    }
}

async fn run_sync(ctx: &Ctx, client: &Client) -> JmapResult<()> {
    let store = &ctx.shared.store;
    let account = &ctx.account.id;
    let first = store.jmap_account_state(account)?.email_state.is_none();
    if first {
        ctx.status(SyncState::Syncing { done: 0, total: 0 });
    }
    let progress = |done: u32, total: u32| {
        if first {
            ctx.status(SyncState::Syncing { done, total });
        }
    };
    let out = sync::incremental_sync(client, store, account, &progress).await?;
    ctx.status(SyncState::Online);
    ctx.shared.changed(out.changed);
    // Sunucunun önizlemesi okunmaz çıkan yeni postalar (önizleme boş kaldı;
    // ör. gönderici düz metin bölümüne stil kuralları sızdırmış): gövdeleri
    // bildirimden önce iner ki kart postanın metnini göstersin. Bekleme
    // sınırlıdır; yetişmezse bildirim önizlemesiz gider, gövde sonra iner.
    let blind: HashSet<MessageId> = store
        .summaries(&out.new_unread)
        .unwrap_or_default()
        .into_iter()
        .filter(|m| m.snippet.is_empty())
        .map(|m| m.id)
        .collect();
    let (first, mut rest): (Vec<_>, Vec<_>) = out
        .prefetch
        .iter()
        .cloned()
        .partition(|(id, _)| blind.contains(id));
    let mut done = Vec::new();
    if !first.is_empty() {
        match tokio::time::timeout(BLIND_WAIT, sync::prefetch(client, store, &first)).await {
            Ok(ids) => done = ids,
            Err(_) => tracing::debug!("gövde bildirimden önce yetişmedi"),
        }
        rest.extend(first.into_iter().filter(|(id, _)| !done.contains(id)));
    }
    ctx.emit_new(&out.new_unread);
    if !rest.is_empty() || !done.is_empty() {
        done.extend(sync::prefetch(client, store, &rest).await);
        if !done.is_empty() {
            let boxes = store
                .jmap_locations(&done)?
                .into_iter()
                .map(|l| l.mailbox_id)
                .collect();
            ctx.shared.changed(boxes);
        }
    }
    Ok(())
}

async fn execute(ctx: &Ctx, client: &Client, cmd: &Command) -> JmapResult<()> {
    match cmd {
        Command::Sync => run_sync(ctx, client).await,
        Command::Resync => {
            let store = &ctx.shared.store;
            store.set_jmap_email_state(&ctx.account.id, None)?;
            store.set_jmap_mailbox_state(&ctx.account.id, None)?;
            run_sync(ctx, client).await
        }
        Command::Flags {
            ids,
            jmap_ids,
            unread,
            starred,
        } => {
            ops::set_keywords(client, jmap_ids, *unread, *starred).await?;
            // Arada çalışan eşitleme eski değeri yazmış olabilir.
            let touched = ctx.shared.store.set_flags(ids, *unread, *starred)?;
            ctx.shared.changed(touched);
            Ok(())
        }
        Command::Move { items, dest } => {
            let dest = match dest {
                Dest::Path(p) => p.clone(),
                Dest::Role(r) => ops::ensure_role_mailbox(client, *r).await?,
            };
            ops::move_emails(client, items, &dest).await?;
            run_sync(ctx, client).await
        }
        Command::Draft { id, raw, remove } => {
            let store = &ctx.shared.store;
            let mut old = remove.clone();
            // Taslak bu arada silindiyse yalnız eski sürümler kalkar.
            let current = store
                .jmap_locations(&[*id])?
                .into_iter()
                .next()
                .filter(|l| l.account_id == ctx.account.id);
            if let Some(loc) = current {
                let saved = send::save_draft(client, raw, None).await?;
                // Kuyrukta bekleyen önceki kayıt sunucuya eklenip bağlanmışsa o da eski sürümdür.
                if let Some(j) = loc.jmap_id.filter(|j| *j != saved.id) {
                    old.push(j);
                }
                let mut touched =
                    store.jmap_bind(*id, &ctx.account.id, &saved.id, saved.blob_id.as_deref())?;
                touched.push(loc.mailbox_id);
                ctx.shared.changed(touched);
            }
            old.sort();
            old.dedup();
            ops::destroy_emails(client, &old).await
        }
        Command::Destroy { jmap_ids } => ops::destroy_emails(client, jmap_ids).await,
        Command::Actions { upto } => run_actions(ctx, client, *upto).await,
    }
}

/// Hesabın şu an Çöp ve İstenmeyen rolündeki kutuları (JMAP kutu kimlikleri).
/// İşlem çalışırken okunur: rolü bu arada değişen kutudan posta silinmez.
fn purgeable_boxes(store: &Store, account_id: &str) -> JmapResult<HashSet<String>> {
    Ok(store
        .mailboxes_for(account_id)?
        .into_iter()
        .filter(|m| is_purgeable(m.mailbox.role))
        .map(|m| m.mailbox.path)
        .collect())
}

/// `since` durumundan beri oluşan ya da değişen postalar; fark
/// hesaplanamıyorsa (ya da çok büyükse) `None`.
async fn changed_since(client: &Client, since: &str) -> JmapResult<Option<HashSet<String>>> {
    let mut out: HashSet<String> = HashSet::new();
    let mut state = since.to_owned();
    loop {
        let res = client
            .call(
                "Email/changes",
                serde_json::json!({ "accountId": client.account_id(), "sinceState": state }),
            )
            .await;
        let c: crate::types::Changes = match res {
            Ok(v) => sync::parse(v)?,
            Err(e) if e.cannot_calculate_changes() => return Ok(None),
            Err(e) => return Err(e),
        };
        out.extend(c.created);
        out.extend(c.updated);
        if out.len() > SWEEP_MAX_CHANGES {
            return Ok(None);
        }
        if !c.has_more_changes || c.new_state == state {
            return Ok(Some(out));
        }
        state = c.new_state;
    }
}

/// Kalıcı kuyruğun tek işlemi. Yerelden silinmiş ama sunucuda duran posta
/// kaldıysa `false` döner (yerel durum baştan eşitlenmeli).
async fn run_action(ctx: &Ctx, client: &Client, action: &Action) -> JmapResult<bool> {
    let store = &ctx.shared.store;
    let account = &ctx.account.id;
    match action {
        Action::Purge { ids } => {
            let kept = ops::purge_emails(client, ids, &purgeable_boxes(store, account)?).await?;
            Ok(kept.is_empty())
        }
        Action::Empty { path, since, .. } => {
            let allowed = purgeable_boxes(store, account)?;
            if !allowed.contains(path) {
                tracing::warn!(account = %account, "boşaltılacak kutu artık çöp ya da istenmeyen değil, atlandı");
                return Ok(true);
            }
            let Some(since) = since else {
                return Ok(true);
            };
            match changed_since(client, since).await? {
                Some(keep) => {
                    ops::sweep_mailbox(client, path, &allowed, &keep).await?;
                    Ok(true)
                }
                None => {
                    // Son görülen durumdan beri ne değiştiği bilinmiyor:
                    // görülmemiş postayı silmemek için tarama yapılmaz.
                    tracing::warn!(account = %account, "kutu sunucuda taranamadı; yalnız yerelde bilinen postalar silindi");
                    Ok(true)
                }
            }
        }
        // IMAP hesaplarının işlemleri; JMAP kuyruğunda işi yoktur.
        _ => {
            tracing::warn!(account = %account, "IMAP işlemi JMAP kuyruğunda, atlandı");
            Ok(true)
        }
    }
}

/// Kalıcı kuyruğu (kimliği `upto`ya kadar) sırayla uygular. Her işlem sunucu
/// onayından sonra silinir; bağlantı koparsa kuyrukta kalır ve yeniden
/// bağlanınca tekrar denenir. Sunucunun reddettiği işlem kuyruğu tıkamasın
/// diye düşürülür. Bir şey uygulandıysa yerel durum eşitlenir; sunucuda
/// kalan posta olduysa baştan.
async fn run_actions(ctx: &Ctx, client: &Client, upto: i64) -> JmapResult<()> {
    let store = &ctx.shared.store;
    let mut ran = false;
    while let Some(qa) = store
        .action_head(&ctx.account.id)?
        .filter(|qa| qa.id <= upto)
    {
        let settled = match run_action(ctx, client, &qa.action).await {
            Ok(settled) => settled,
            Err(e) if e.is_connection() || matches!(e, JmapError::Auth) => return Err(e),
            Err(e) => {
                tracing::warn!(account = %ctx.account.id, error = %e, "JMAP kalıcı işlemi başarısız, düşürüldü");
                ctx.status(SyncState::Error {
                    message: e.to_app().message,
                });
                false
            }
        };
        store.action_done(qa.id)?;
        if !settled {
            // Yerelden silinen ama sunucuda duran posta var (sunucu reddetti
            // ya da posta çöpte değildi): sessizce kaybolmasın diye hesap
            // baştan eşitlenir, sunucudaki postalar listeye geri döner.
            store.set_jmap_email_state(&ctx.account.id, None)?;
        }
        ran = true;
    }
    if ran {
        run_sync(ctx, client).await?;
    }
    Ok(())
}

// ---------------------------------------------------------- durum akışı

async fn push_loop(ctx: Arc<Ctx>, tx: UnboundedSender<Command>) {
    let timing = ctx.shared.timing;
    let mut backoff = timing.min_backoff;
    let idle = Duration::from_secs(u64::from(timing.ping_secs.max(5)) * 3);
    loop {
        let res = async {
            let client = ctx.shared.client(&ctx.account).await?;
            push::listen(
                &client,
                "Email,Mailbox",
                timing.ping_secs,
                idle,
                || {
                    ctx.push_ok.store(true, Ordering::SeqCst);
                    // Kopukken kaçan değişiklikleri al.
                    let _ = tx.send(Command::Sync);
                },
                || {
                    // Ekran kapalı telefonda işlemci eşitleme ve bildirim
                    // bitmeden uykuya dönmesin (`EventSink::keep_awake`).
                    ctx.shared.sink.keep_awake();
                    let _ = tx.send(Command::Sync);
                },
            )
            .await
        }
        .await;
        let was_connected = ctx.push_ok.swap(false, Ordering::SeqCst);
        if tx.is_closed() {
            return;
        }
        if let Err(e) = res {
            tracing::debug!(account = %ctx.account.id, error = %e, "durum akışı kesildi");
            if matches!(e, JmapError::Auth) || e.is_connection() {
                ctx.shared.forget(&ctx.account.id);
            }
        }
        if was_connected {
            backoff = timing.min_backoff;
        }
        tokio::time::sleep(jittered(backoff, timing.max_backoff)).await;
        backoff = (backoff * 2).min(timing.max_backoff);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kuyruga_eklemede_esitleme_yinelenmez() {
        let mut q = VecDeque::new();
        enqueue(&mut q, Command::Sync);
        enqueue(&mut q, Command::Sync);
        enqueue(
            &mut q,
            Command::Destroy {
                jmap_ids: vec!["j".into()],
            },
        );
        enqueue(
            &mut q,
            Command::Destroy {
                jmap_ids: vec!["j".into()],
            },
        );
        enqueue(&mut q, Command::Resync);
        enqueue(&mut q, Command::Resync);
        // Baştan eşitleme bekliyorken sıradan eşitleme gereksizdir.
        enqueue(&mut q, Command::Sync);
        assert_eq!(q.len(), 4, "{}", q.len());
        assert!(matches!(q[0], Command::Sync));
        assert!(matches!(q[3], Command::Resync));
    }

    #[test]
    fn geri_cekilme_payi_sinirli() {
        let max = Duration::from_secs(300);
        for _ in 0..50 {
            let b = Duration::from_secs(8);
            let j = jittered(b, max);
            assert!(j >= b && j <= b + b / 4, "{j:?}");
        }
        assert_eq!(jittered(max, max), max);
        assert_eq!(jittered(Duration::ZERO, max), Duration::ZERO);
    }

    #[test]
    fn komut_sirasi_ve_birlestirme() {
        let mut q: VecDeque<Command> = VecDeque::from([
            Command::Sync,
            Command::Sync,
            Command::Flags {
                ids: vec![1],
                jmap_ids: vec!["M1".into()],
                unread: Some(false),
                starred: None,
            },
            Command::Sync,
        ]);
        assert!(matches!(next_command(&mut q), Some(Command::Flags { .. })));
        assert!(matches!(next_command(&mut q), Some(Command::Sync)));
        assert!(next_command(&mut q).is_none());

        let mut q: VecDeque<Command> = VecDeque::from([
            Command::Sync,
            Command::Resync,
            Command::Destroy {
                jmap_ids: vec!["M1".into()],
            },
            Command::Resync,
            Command::Sync,
        ]);
        assert!(matches!(next_command(&mut q), Some(Command::Resync)));
        assert!(matches!(
            next_command(&mut q),
            Some(Command::Destroy { .. })
        ));
        assert!(
            next_command(&mut q).is_none(),
            "baştan eşitleme hepsini kapsar"
        );
    }
}
