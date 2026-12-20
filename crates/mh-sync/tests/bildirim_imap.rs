//! Yeni posta bildirimi kararı (`sync_mailbox` → `new_unread`): süreç içi
//! sahte IMAP sunucusuna karşı. Ağ gerekmez; her test kendi sunucusunu açar.

mod fake_imap;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use fake_imap::Server;
use mh_core::{
    Account, AccountKind, MailboxRole, MessageSummary, Security, ServerConfig, SyncStatus,
};
use mh_store::{MailboxInfo, Store};
use mh_sync::{connect, sync_mailbox, EventSink, MemorySecrets, SecretStore, SyncManager};

const ACC: &str = "t";
const PASS: &str = "parola";

fn cfg(port: u16) -> ServerConfig {
    ServerConfig {
        host: "127.0.0.1".into(),
        port,
        security: Security::None,
        username: "furkan".into(),
    }
}

fn account(port: u16) -> Account {
    Account {
        id: ACC.into(),
        name: "Test".into(),
        email: "furkan@ornek.test".into(),
        display_name: "Furkan".into(),
        color: "#4C6FD8".into(),
        kind: AccountKind::Imap,
        imap: Some(cfg(port)),
        smtp: None,
        jmap_url: None,
        signatures: Vec::new(),
        signature_new: None,
        signature_reply: None,
        created_at: 0,
        auth: Default::default(),
        notify: true,
    }
}

fn mail(mid: &str) -> Vec<u8> {
    format!(
        "From: Ayse <ayse@ornek.test>\r\nTo: Furkan <furkan@ornek.test>\r\nSubject: Posta {mid}\r\n\
         Message-ID: <{mid}@ornek.test>\r\nDate: Tue, 13 Oct 2026 09:00:00 +0300\r\n\
         MIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nMerhaba {mid}.\r\n"
    )
    .into_bytes()
}

fn store_with_inbox(port: u16) -> Arc<Store> {
    let store = Arc::new(Store::open_in_memory().unwrap());
    store.insert_account(&account(port)).unwrap();
    store
        .upsert_mailbox(ACC, "INBOX", "INBOX", MailboxRole::Inbox, None, false)
        .unwrap();
    store
}

fn inbox(store: &Store) -> MailboxInfo {
    store.mailbox(&format!("{ACC}:INBOX")).unwrap().unwrap()
}

/// Yeni açılmış (boş) posta kutusu: ilk eşitleme bir şey indirmez, oraya
/// düşen ilk posta "ilk eşitleme" sayılıp sessizce yutulmamalı.
#[tokio::test]
async fn bos_gelen_kutusuna_dusen_ilk_posta_bildirilir() {
    let server = Server::start().await;
    let store = store_with_inbox(server.port);
    let mut s = connect(&cfg(server.port), PASS).await.unwrap();

    let out = sync_mailbox(&mut s, &store, &inbox(&store), true)
        .await
        .unwrap();
    assert!(out.new_unread.is_empty());

    server.with(|st| st.deliver("INBOX", mail("ilk"), &[]));
    let out = sync_mailbox(&mut s, &store, &inbox(&store), true)
        .await
        .unwrap();
    assert_eq!(
        out.new_unread.len(),
        1,
        "boş kutuya gelen ilk posta bildirilir"
    );

    server.with(|st| st.deliver("INBOX", mail("ikinci"), &[]));
    let out = sync_mailbox(&mut s, &store, &inbox(&store), true)
        .await
        .unwrap();
    assert_eq!(out.new_unread.len(), 1);
}

/// İlk eşitleme yarıda kaldıysa (UIDVALIDITY yazıldı, filigran ilerlemedi)
/// sonraki eşitleme hâlâ ilk eşitlemedir: kutudaki eski postalar bildirim
/// seli üretmez.
#[tokio::test]
async fn yarida_kalan_ilk_esitleme_eski_postalari_bildirmez() {
    let server = Server::start().await;
    server.with(|st| {
        for i in 1..=3 {
            st.deliver("INBOX", mail(&format!("eski{i}")), &[]);
        }
    });
    let store = store_with_inbox(server.port);
    // Yarıda kalan ilk eşitlemenin bıraktığı durum: UIDVALIDITY var,
    // filigran ve UIDNEXT yok.
    store
        .set_mailbox_sync_state(&format!("{ACC}:INBOX"), Some(7), None, 0)
        .unwrap();
    let mut s = connect(&cfg(server.port), PASS).await.unwrap();
    let out = sync_mailbox(&mut s, &store, &inbox(&store), true)
        .await
        .unwrap();
    assert!(out.new_unread.is_empty(), "eski postalar bildirilmez");
}

/// UIDVALIDITY değişince kutu baştan indirilir; bu ilk eşitleme yarıda
/// kalsa da sonraki eşitlemede eski postalar bildirilmez.
#[tokio::test]
async fn uidvalidity_degisince_yeniden_indirme_bildirim_uretmez() {
    let server = Server::start().await;
    server.with(|st| st.deliver("INBOX", mail("a"), &["\\Seen"]));
    let store = store_with_inbox(server.port);
    let mut s = connect(&cfg(server.port), PASS).await.unwrap();
    sync_mailbox(&mut s, &store, &inbox(&store), true)
        .await
        .unwrap();

    // Sunucu kutuyu yeniden kurdu: yeni UIDVALIDITY, okunmamış postalar.
    server.with(|st| {
        let b = st.mailbox_mut("INBOX");
        b.uidvalidity = 8;
        b.msgs.clear();
        for i in 1..=3 {
            st.deliver("INBOX", mail(&format!("yeni{i}")), &[]);
        }
    });
    let out = sync_mailbox(&mut s, &store, &inbox(&store), true)
        .await
        .unwrap();
    assert!(
        out.new_unread.is_empty(),
        "yeniden indirme bildirim üretmez"
    );

    // Yeniden indirmeden sonra gelen posta yine bildirilir.
    server.with(|st| st.deliver("INBOX", mail("sonra"), &[]));
    let out = sync_mailbox(&mut s, &store, &inbox(&store), true)
        .await
        .unwrap();
    assert_eq!(out.new_unread.len(), 1);
}

#[derive(Default)]
struct Recorder {
    new_mail: Mutex<Vec<MessageSummary>>,
    awake: AtomicUsize,
}

impl EventSink for Recorder {
    fn sync_status(&self, _: SyncStatus) {}
    fn changed(&self, _: Vec<String>) {}
    fn new_mail(&self, _: &Account, messages: Vec<MessageSummary>) {
        self.new_mail.lock().unwrap().extend(messages);
    }
    fn keep_awake(&self) {
        self.awake.fetch_add(1, Ordering::SeqCst);
    }
}

async fn wait_for(what: &str, mut f: impl FnMut() -> bool) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
    while !f() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "zaman aşımı: {what}"
        );
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
}

/// IDLE: sunucu "yeni posta" deyince motor yoklamayı (2 dk) beklemeden
/// eşitler ve bildirir; eşitlemeden önce kabuktan cihazı uyanık tutmasını
/// ister (telefonda ekran kapalıyken işlemci eşitleme bitmeden uyumasın).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn idle_yeni_postayi_hemen_bildirir_ve_cihazi_uyanik_tutar() {
    let server = Server::start().await;
    server.with(|st| {
        st.idle = true;
        st.deliver("INBOX", mail("eski"), &["\\Seen"]);
    });
    let store = store_with_inbox(server.port);
    let rec = Arc::new(Recorder::default());
    let secrets = Arc::new(MemorySecrets::new());
    secrets.set(ACC, PASS).unwrap();
    let mgr = SyncManager::new(
        store.clone(),
        secrets as Arc<dyn SecretStore>,
        rec.clone(),
        tokio::runtime::Handle::current(),
    );
    mgr.start(account(server.port));

    // İlk eşitleme bitti ve IDLE kuruldu.
    wait_for("ilk eşitleme", || inbox(&store).highest_uid == 1).await;
    wait_for("IDLE", || server.with(|st| st.count("IDLE") > 0)).await;
    assert!(
        rec.new_mail.lock().unwrap().is_empty(),
        "eski posta bildirilmez"
    );
    assert_eq!(rec.awake.load(Ordering::SeqCst), 0);

    server.with(|st| st.deliver("INBOX", mail("yeni"), &[]));
    wait_for("bildirim", || rec.new_mail.lock().unwrap().len() == 1).await;
    assert_eq!(rec.new_mail.lock().unwrap()[0].subject, "Posta yeni");
    assert!(
        rec.awake.load(Ordering::SeqCst) >= 1,
        "IDLE haberi cihazı uyanık tutar"
    );
    mgr.stop(ACC);
}
