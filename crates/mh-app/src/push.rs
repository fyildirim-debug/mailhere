//! Sunucu itmesi (push): posta sunucusu yeni postayı Mailhere bildirim
//! aktarıcısına (`crates/mh-relay`), aktarıcı Firebase ile telefona haber
//! verir; telefon uykudayken de hemen uyanıp eşitler. Ayrıntı: `docs/PUSH.md`.
//!
//! Bu modül platformdan bağımsızdır: Firebase kayıt jetonunu kabuk kasaya
//! [`TOKEN_KEY`] adıyla yazar (yalnız Android'de vardır; masaüstünde jeton
//! olmadığından her şey sessizce boş geçer). Çekirdek açılınca ve 6 saatte
//! bir [`refresh`] aboneleri düzenler:
//!
//! 1. Jeton değiştiyse aktarıcıdaki aboneler yeni jetona taşınır.
//! 2. Silinen hesabın abonesi aktarıcıdan silinir.
//! 3. Her JMAP hesabı için aktarıcıda abone açılır ve posta sunucusunda
//!    `PushSubscription` kurulur (yalnız `EmailDelivery`: okundu/taşındı gibi
//!    değişiklikler telefonu uyandırmaz). Sunucu doğrulama kodunu aktarıcı
//!    üzerinden yollar; [`handle`] kodu sunucuya geri verir.
//! 4. Bitmesine 2 günden az kalan abonelik 7 gün uzatılır; aktarıcıya haftada
//!    bir canlılık bildirilir (30 gün sessiz abone orada silinir).
//!
//! IMAP hesabının sunucusu JMAP de konuşuyorsa (Stalwart gibi) abonelik aynı
//! sunucunun JMAP ucunda (`https://<IMAP sunucusu>/.well-known/jmap`) aynı
//! kullanıcı adı ve parolayla kurulur; eşitleme IMAP'te kalır, itme yalnız
//! IMAP eşitlemesini tetikler. Parola IMAP sunucusunun kendi adı dışına
//! gitmez. JMAP'i olmayan sunucu bir hafta yeniden denenmez.
//!
//! Microsoft hesaplarında (Office 365, Outlook.com) abonelik Microsoft
//! Graph'ta kurulur: gelen kutusuna yeni ileti düşünce Graph aktarıcının
//! `/v1/graph/{id}` ucuna haber verir (`clientState` aktarıcının bu aboneye
//! ayırdığı anahtardır). Graph jetonu posta jetonundan ayrıdır
//! (`mh_sync::GRAPH_SCOPES`, `Mail.ReadBasic`); uygulama kaydında izin ya da
//! yönetici onayı yoksa itme kurulmaz, posta IMAP IDLE ile gelmeye devam
//! eder; düzenleme izin beklenirken 30 dakikada bir yinelenir, Microsoft
//! ile girişte hemen tetiklenir. Abonelik 7 günden kısadır, 2
//! günden az kalınca uzatılır.
//!
//! Gmail (`users.watch`) için aktarıcı ucu hazırdır; uygulama tarafı
//! [`Saglayici`] ile genişler (OAuth izni gelince).
//!
//! Gizlilik: aktarıcıya ne parola ne posta adresi (JMAP'te) gider; aktarıcı
//! yalnız "şu abone değişti" bilir. Yönetim anahtarı ve durum kasada
//! ([`STATE_KEY`]) durur, günlüğe yazılmaz.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use mh_core::{Account, AccountKind, AppError, AppResult, AuthKind, ErrorCode};
use mh_jmap::JmapManager;
use mh_store::Store;
use mh_sync::{SecretStore, SyncManager};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::state::{now_ms, AppState};

/// Varsayılan aktarıcı; geliştirmede `MAILHERE_RELAY_URL` ile değişir.
pub const RELAY_URL: &str = "https://mailhere-push.arnexlab.com";
/// Kabuğun Firebase kayıt jetonunu yazdığı kasa adı.
pub const TOKEN_KEY: &str = "push-jeton";
/// Abonelerin durumu (kasada; aktarıcı yönetim anahtarlarını taşır).
pub const STATE_KEY: &str = "push-durum";
/// Çekirdek yokken gelen doğrulama iletisi (kabuk yazar, düzenleme uygular).
pub const PENDING_KEY: &str = "push-bekleyen";

const GUN_MS: i64 = 24 * 3600 * 1000;
/// İstenen abonelik süresi (sunucu kısaltabilir).
const SURE_MS: i64 = 7 * GUN_MS;
/// Graph aboneliği: Outlook iletilerinde en çok 10080 dakikadan kısa.
const GRAPH_SURE_MS: i64 = 7 * GUN_MS - 3600 * 1000;
// Outlook iletisi aboneliği 10080 dakikadan kısa olmalı ve uzatma eşiğinden
// uzun (yoksa her düzenlemede uzatılır).
const _: () = assert!(GRAPH_SURE_MS < 10_080 * 60 * 1000 && GRAPH_SURE_MS > UZAT_ESIGI_MS);
/// Microsoft Graph API kökü.
const GRAPH_URL: &str = "https://graph.microsoft.com/v1.0";
/// Gelen kutusundaki yeni iletiler.
const GRAPH_KAYNAK: &str = "me/mailFolders('inbox')/messages";
/// Bundan az kalınca uzatılır.
const UZAT_ESIGI_MS: i64 = 2 * GUN_MS;
/// Aktarıcıya canlılık aralığı.
const CANLILIK_MS: i64 = 6 * GUN_MS;
/// Düzenleme aralığı (çekirdek açıkken).
const ARALIK: Duration = Duration::from_secs(6 * 3600);
/// Microsoft Graph izni beklenirken (ya da Graph jetonu geçici olarak
/// alınamadıysa) düzenleme aralığı: izin sonradan verilince itme bu süre
/// içinde kendiliğinden kurulur.
const IZIN_ARALIK: Duration = Duration::from_secs(30 * 60);

/// Bir sonraki düzenlemeye kadar beklenecek süre.
pub fn sonraki_aralik(izin_bekleniyor: bool) -> Duration {
    if izin_bekleniyor {
        IZIN_ARALIK
    } else {
        ARALIK
    }
}
/// JMAP'i olmayan IMAP sunucusu bu süre yeniden denenmez.
const JMAPSIZ_MS: i64 = 7 * GUN_MS;
const HTTP_SURE: Duration = Duration::from_secs(15);

/// Sunucu itmesi sağlayıcısı (aktarıcıdaki adlarla).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Saglayici {
    Jmap,
    Gmail,
    Graph,
}

impl Saglayici {
    pub fn ad(self) -> &'static str {
        match self {
            Self::Jmap => "jmap",
            Self::Gmail => "gmail",
            Self::Graph => "graph",
        }
    }
}

/// Hesabın itme sağlayıcısı; yalnız etkin olanlar. Gmail, OAuth izni
/// (Gmail API `users.watch`) eklenince burada açılır.
pub fn saglayici(account: &Account) -> Option<Saglayici> {
    match account.kind {
        AccountKind::Jmap if mh_jmap::is_syncable(account) => Some(Saglayici::Jmap),
        AccountKind::Imap
            if account.auth == AuthKind::Microsoft && mh_sync::is_syncable(account) =>
        {
            Some(Saglayici::Graph)
        }
        AccountKind::Imap if imap_jmap_adresi(account).is_some() => Some(Saglayici::Jmap),
        _ => None,
    }
}

/// Parolalı IMAP hesabında sunucunun olası JMAP oturum adresi: IMAP
/// sunucusunun kendi adı (parola başka ada gitmez).
pub fn imap_jmap_adresi(account: &Account) -> Option<String> {
    if !mh_sync::is_syncable(account) || account.auth != AuthKind::Password {
        return None;
    }
    let host = account.imap.as_ref()?.host.trim().trim_end_matches('.');
    if host.is_empty() || host.contains(['/', '@', '?', '#', ' ']) {
        return None;
    }
    Some(format!("https://{host}/.well-known/jmap"))
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Durum {
    /// Abonelerin bağlı olduğu Firebase jetonu.
    #[serde(default)]
    pub jeton: Option<String>,
    #[serde(default)]
    pub hesaplar: BTreeMap<String, Abone>,
    /// JMAP ucu bulunamayan IMAP hesapları ve son deneme (ms).
    #[serde(default)]
    pub jmapsiz: BTreeMap<String, i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Abone {
    pub saglayici: String,
    pub relay_id: String,
    pub relay_gizli: String,
    /// Sağlayıcıya verilen adres (aktarıcının bu aboneye ayırdığı uç).
    pub url: String,
    /// Posta sunucusundaki `PushSubscription` kimliği.
    #[serde(default)]
    pub uzak_id: Option<String>,
    /// Aboneliğin bitişi (ms).
    #[serde(default)]
    pub bitis: Option<i64>,
    #[serde(default)]
    pub dogrulandi: bool,
    /// Aktarıcıya son canlılık (ms).
    #[serde(default)]
    pub canlilik: i64,
    /// Graph aboneliğinin `clientState` değeri (aktarıcı verir; bildirim
    /// bununla eşlenir).
    #[serde(default)]
    pub istemci_durumu: Option<String>,
}

/// Bir hesap için yapılacak iş.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Is {
    /// Aktarıcıda abone yok: aç, sonra sunucuda abonelik kur.
    Ac(String),
    /// Aktarıcıda abone var, sunucuda abonelik yok: kur.
    Kur(String),
    /// Abonelik bitmek üzere: uzat.
    Uzat(String),
    /// Aktarıcıya canlılık bildir.
    Canlilik(String),
    /// Hesap gitti: aktarıcıdan sil.
    Sil(String),
}

/// Saf karar: durum, itme açılabilen hesaplar ve şimdiki zamandan yapılacak işler.
pub fn planla(d: &Durum, hesaplar: &[String], simdi: i64) -> Vec<Is> {
    let mut isler = Vec::new();
    for id in d.hesaplar.keys() {
        if !hesaplar.contains(id) {
            isler.push(Is::Sil(id.clone()));
        }
    }
    for id in hesaplar {
        match d.hesaplar.get(id) {
            None => isler.push(Is::Ac(id.clone())),
            Some(a) => {
                match (&a.uzak_id, a.bitis) {
                    (None, _) => isler.push(Is::Kur(id.clone())),
                    (Some(_), Some(b)) if b - simdi < UZAT_ESIGI_MS => {
                        isler.push(Is::Uzat(id.clone()))
                    }
                    (Some(_), None) => isler.push(Is::Uzat(id.clone())),
                    _ => {}
                }
                if simdi - a.canlilik >= CANLILIK_MS {
                    isler.push(Is::Canlilik(id.clone()));
                }
            }
        }
    }
    isler
}

/// Aktarıcının telefona yolladığı iletiler (Firebase veri iletisi).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ileti {
    /// Sunucu aboneliği doğrulama kodu yolladı.
    Dogrula {
        abone: String,
        abonelik: String,
        kod: String,
    },
    /// Posta kutusunda değişiklik: eşitle.
    Degisti { abone: String },
    /// Firebase jetonu yenilendi (kabuk yollar).
    Jeton,
}

/// Kabuğun verdiği JSON (Firebase `data` alanları ya da `{"t":"jeton"}`).
pub fn ileti_coz(json: &str) -> Option<Ileti> {
    let v: Value = serde_json::from_str(json).ok()?;
    let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_owned);
    match s("t")?.as_str() {
        "dogrula" => Some(Ileti::Dogrula {
            abone: s("a")?,
            abonelik: s("s")?,
            kod: s("k")?,
        }),
        "degisti" => Some(Ileti::Degisti { abone: s("a")? }),
        "jeton" => Some(Ileti::Jeton),
        _ => None,
    }
}

/// JMAP UTCDate (RFC 3339, saniye, `Z`).
fn utc_tarih(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .unwrap_or_default()
        .format("%Y-%m-%dT%H:%M:%SZ")
        .to_string()
}

fn utc_ms(s: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|d| d.timestamp_millis())
}

/// `PushSubscription/set` yanıtındaki sonuç.
#[derive(Debug, PartialEq)]
pub enum SetSonuc {
    Olustu { id: String, bitis: Option<i64> },
    Guncellendi { bitis: Option<i64> },
    Yok,
    Hata(String),
}

/// `create` yanıtı (`k` anahtarıyla).
pub fn olusturma_coz(v: &Value, k: &str) -> SetSonuc {
    if let Some(c) = v.get("created").and_then(|c| c.get(k)) {
        if let Some(id) = c.get("id").and_then(Value::as_str) {
            return SetSonuc::Olustu {
                id: id.to_owned(),
                bitis: c.get("expires").and_then(Value::as_str).and_then(utc_ms),
            };
        }
    }
    hata_coz(v.get("notCreated").and_then(|n| n.get(k)))
}

/// `update` yanıtı (abonelik kimliğiyle).
pub fn guncelleme_coz(v: &Value, id: &str) -> SetSonuc {
    if let Some(u) = v.get("updated").and_then(|u| u.get(id)) {
        return SetSonuc::Guncellendi {
            bitis: u.get("expires").and_then(Value::as_str).and_then(utc_ms),
        };
    }
    hata_coz(v.get("notUpdated").and_then(|n| n.get(id)))
}

/// Graph abonelik isteğinin gövdesi (`POST /subscriptions`).
pub fn graph_govde(url: &str, istemci_durumu: &str, bitis_ms: i64) -> Value {
    json!({
        "changeType": "created",
        "notificationUrl": url,
        "resource": GRAPH_KAYNAK,
        "expirationDateTime": utc_tarih(bitis_ms),
        "clientState": istemci_durumu,
    })
}

/// Graph abonelik yanıtı: oluşturma (kimlikli) ya da uzatma; 404 abonelik
/// yok (süresi dolmuş ya da silinmiş).
pub fn graph_coz(durum: u16, v: &Value) -> SetSonuc {
    let bitis = v
        .get("expirationDateTime")
        .and_then(Value::as_str)
        .and_then(utc_ms);
    match durum {
        200..=299 => match v.get("id").and_then(Value::as_str) {
            Some(id) => SetSonuc::Olustu {
                id: id.to_owned(),
                bitis,
            },
            None => SetSonuc::Guncellendi { bitis },
        },
        404 => SetSonuc::Yok,
        _ => SetSonuc::Hata(
            v.get("error")
                .and_then(|e| e.get("code"))
                .and_then(Value::as_str)
                .map_or_else(|| durum.to_string(), str::to_owned),
        ),
    }
}

fn hata_coz(e: Option<&Value>) -> SetSonuc {
    match e.and_then(|e| e.get("type")).and_then(Value::as_str) {
        Some("notFound") => SetSonuc::Yok,
        Some(t) => SetSonuc::Hata(t.to_owned()),
        None => SetSonuc::Hata("yanıt yok".to_owned()),
    }
}

// ------------------------------------------------------------------ aktarıcı

fn relay_url() -> String {
    crate::state::dev_env("MAILHERE_RELAY_URL")
        .unwrap_or_else(|| RELAY_URL.to_owned())
        .trim_end_matches('/')
        .to_owned()
}

fn http() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(HTTP_SURE)
        .https_only(!cfg!(debug_assertions))
        .build()
        .unwrap_or_default()
}

fn ag_hatasi(e: impl std::fmt::Display) -> AppError {
    AppError::new(
        ErrorCode::Network,
        format!("Bildirim aktarıcısına ulaşılamadı: {e}"),
    )
}

#[derive(Deserialize)]
struct RelayKayit {
    id: String,
    gizli: String,
    url: String,
    /// Graph aboneliğine verilecek `clientState`.
    #[serde(default, rename = "clientState")]
    istemci_durumu: Option<String>,
}

fn graph_http() -> reqwest::Client {
    // Abonelik kurulurken Graph aktarıcının adresini sınar (10 sn'ye kadar).
    reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .https_only(true)
        .build()
        .unwrap_or_default()
}

fn graph_izni_yok() -> AppError {
    AppError::new(
        ErrorCode::Auth,
        "Microsoft Graph izni yok: uygulama kaydına Mail.ReadBasic eklenip onaylanınca anlık bildirim açılır.",
    )
}

async fn relay_ac(fcm: &str, s: Saglayici) -> AppResult<RelayKayit> {
    let govde = json!({ "fcm": fcm, "saglayici": s.ad() }).to_string();
    let y = http()
        .post(format!("{}/v1/abone", relay_url()))
        .header("content-type", "application/json")
        .body(govde)
        .send()
        .await
        .map_err(ag_hatasi)?;
    let durum = y.status();
    let metin = y.text().await.map_err(ag_hatasi)?;
    if !durum.is_success() {
        return Err(ag_hatasi(format!("{durum}")));
    }
    serde_json::from_str(&metin).map_err(ag_hatasi)
}

/// Jeton güncelleme ya da canlılık. `Ok(false)`: aktarıcıda abone yok.
async fn relay_guncelle(a: &Abone, fcm: Option<&str>) -> AppResult<bool> {
    let govde = match fcm {
        Some(f) => json!({ "fcm": f }).to_string(),
        None => "{}".to_owned(),
    };
    let y = http()
        .put(format!("{}/v1/abone/{}", relay_url(), a.relay_id))
        .bearer_auth(&a.relay_gizli)
        .header("content-type", "application/json")
        .body(govde)
        .send()
        .await
        .map_err(ag_hatasi)?;
    match y.status().as_u16() {
        200..=299 => Ok(true),
        404 => Ok(false),
        s => Err(ag_hatasi(s)),
    }
}

async fn relay_sil(a: &Abone) {
    let r = http()
        .delete(format!("{}/v1/abone/{}", relay_url(), a.relay_id))
        .bearer_auth(&a.relay_gizli)
        .send()
        .await;
    if let Err(e) = r {
        tracing::debug!(error = %e, "aktarıcı abonesi silinemedi");
    }
}

// ------------------------------------------------------------------ çekirdek

/// Push'un kullandığı çekirdek parçaları (pencereli ve etkinliksiz çekirdekte aynı).
#[derive(Clone)]
pub struct Parcalar {
    pub store: Arc<Store>,
    pub secrets: Arc<dyn SecretStore>,
    pub jmap: Arc<JmapManager>,
    pub sync: Arc<SyncManager>,
}

impl Parcalar {
    pub fn of(state: &AppState) -> Self {
        Self {
            store: state.store.clone(),
            secrets: state.secrets.clone(),
            jmap: state.jmap.clone(),
            sync: state.sync.clone(),
        }
    }

    fn durum_oku(&self) -> Durum {
        match self.secrets.get(STATE_KEY) {
            Ok(Some(s)) => serde_json::from_str(&s).unwrap_or_default(),
            _ => Durum::default(),
        }
    }

    fn durum_yaz(&self, d: &Durum) {
        let metin = serde_json::to_string(d).unwrap_or_default();
        if let Err(e) = self.secrets.set(STATE_KEY, &metin) {
            tracing::warn!(error = %e.message, "itme durumu kaydedilemedi");
        }
    }

    fn jeton(&self) -> Option<String> {
        self.secrets
            .get(TOKEN_KEY)
            .ok()
            .flatten()
            .map(|t| t.trim().to_owned())
            .filter(|t| !t.is_empty())
    }

    async fn yan_istemci(&self, account: &Account) -> mh_jmap::JmapResult<mh_jmap::Client> {
        yan_istemci(&self.secrets, account).await
    }

    /// Hesabın JMAP oturumunda tek yöntem: JMAP hesabında eşitlemenin
    /// oturumu, IMAP hesabında sunucunun JMAP ucu.
    async fn cagir(&self, account: &Account, method: &str, args: Value) -> AppResult<Value> {
        if account.kind == AccountKind::Jmap {
            return self.jmap.session_call(account, method, args).await;
        }
        let c = self.yan_istemci(account).await.map_err(|e| e.to_app())?;
        c.call(method, args).await.map_err(|e| e.to_app())
    }

    /// Graph API isteği: (HTTP durumu, JSON gövde). İzin yoksa `Auth`.
    async fn graph_istek(
        &self,
        account: &Account,
        method: reqwest::Method,
        yol: &str,
        govde: Option<Value>,
    ) -> AppResult<(u16, Value)> {
        let jeton = self
            .sync
            .tokens()
            .graph_token(&self.secrets, account)
            .await?
            .ok_or_else(graph_izni_yok)?;
        let mut istek = graph_http()
            .request(method, format!("{GRAPH_URL}{yol}"))
            .bearer_auth(jeton);
        if let Some(g) = govde {
            istek = istek
                .header("content-type", "application/json")
                .body(g.to_string());
        }
        let y = istek.send().await.map_err(|e| {
            AppError::new(
                ErrorCode::Network,
                format!("Microsoft Graph'a ulaşılamadı: {e}"),
            )
        })?;
        let durum = y.status().as_u16();
        let metin = y.text().await.unwrap_or_default();
        Ok((durum, serde_json::from_str(&metin).unwrap_or(Value::Null)))
    }

    async fn graph_kur(&self, account: &Account, a: &mut Abone, simdi: i64) -> AppResult<()> {
        let durum = a.istemci_durumu.clone().ok_or_else(|| {
            AppError::new(
                ErrorCode::Internal,
                "Aktarıcı Graph anahtarı vermedi; abone yeniden açılacak.",
            )
        })?;
        let govde = graph_govde(&a.url, &durum, simdi + GRAPH_SURE_MS);
        let (d, v) = self
            .graph_istek(
                account,
                reqwest::Method::POST,
                "/subscriptions",
                Some(govde),
            )
            .await?;
        match graph_coz(d, &v) {
            SetSonuc::Olustu { id, bitis } => {
                a.uzak_id = Some(id);
                a.bitis = Some(bitis.unwrap_or(simdi + GRAPH_SURE_MS));
                // Graph adresi abonelik kurulurken doğrular.
                a.dogrulandi = true;
                tracing::info!("Microsoft Graph bildirim aboneliği kuruldu");
                Ok(())
            }
            SetSonuc::Hata(t) => Err(AppError::new(
                ErrorCode::Internal,
                format!("Microsoft Graph bildirim aboneliğini kabul etmedi ({t})."),
            )),
            _ => Err(AppError::new(
                ErrorCode::Internal,
                "Microsoft Graph bildirim aboneliğini kabul etmedi.",
            )),
        }
    }

    async fn graph_uzat(&self, account: &Account, a: &mut Abone, simdi: i64) -> AppResult<()> {
        let Some(id) = a.uzak_id.clone() else {
            return self.graph_kur(account, a, simdi).await;
        };
        let govde = json!({ "expirationDateTime": utc_tarih(simdi + GRAPH_SURE_MS) });
        let (d, v) = self
            .graph_istek(
                account,
                reqwest::Method::PATCH,
                &format!("/subscriptions/{id}"),
                Some(govde),
            )
            .await?;
        match graph_coz(d, &v) {
            SetSonuc::Olustu { bitis, .. } | SetSonuc::Guncellendi { bitis } => {
                a.bitis = Some(bitis.unwrap_or(simdi + GRAPH_SURE_MS));
                Ok(())
            }
            SetSonuc::Yok => {
                a.uzak_id = None;
                self.graph_kur(account, a, simdi).await
            }
            SetSonuc::Hata(t) => Err(AppError::new(
                ErrorCode::Internal,
                format!("Microsoft Graph bildirim aboneliği uzatılamadı ({t})."),
            )),
        }
    }

    async fn abonelik_kur(&self, account: &Account, a: &mut Abone, simdi: i64) -> AppResult<()> {
        if a.saglayici == Saglayici::Graph.ad() {
            return self.graph_kur(account, a, simdi).await;
        }
        let mut turler = json!(["EmailDelivery"]);
        for deneme in 0..2 {
            let args = json!({
                "create": { "k": {
                    "deviceClientId": format!("mailhere:{}", a.relay_id),
                    "url": a.url,
                    "types": turler,
                    "expires": utc_tarih(simdi + SURE_MS),
                }}
            });
            let v = self.cagir(account, "PushSubscription/set", args).await?;
            match olusturma_coz(&v, "k") {
                SetSonuc::Olustu { id, bitis } => {
                    a.uzak_id = Some(id);
                    a.bitis = Some(bitis.unwrap_or(simdi + SURE_MS));
                    a.dogrulandi = false;
                    return Ok(());
                }
                // Sunucu EmailDelivery türünü tanımıyorsa posta değişikliklerine düşülür.
                SetSonuc::Hata(t) if deneme == 0 && t == "invalidProperties" => {
                    turler = json!(["Email"]);
                }
                SetSonuc::Hata(t) => {
                    return Err(AppError::new(
                        ErrorCode::Internal,
                        format!("Sunucu bildirim aboneliğini kabul etmedi ({t})."),
                    ))
                }
                _ => break,
            }
        }
        Err(AppError::new(
            ErrorCode::Internal,
            "Sunucu bildirim aboneliğini kabul etmedi.",
        ))
    }

    /// Aboneliği uzatır; sunucuda yoksa yeniden kurar.
    async fn uzat(&self, account: &Account, a: &mut Abone, simdi: i64) -> AppResult<()> {
        if a.saglayici == Saglayici::Graph.ad() {
            return self.graph_uzat(account, a, simdi).await;
        }
        let Some(id) = a.uzak_id.clone() else {
            return self.abonelik_kur(account, a, simdi).await;
        };
        let args = json!({ "update": { (id.clone()): { "expires": utc_tarih(simdi + SURE_MS) } } });
        let v = self.cagir(account, "PushSubscription/set", args).await?;
        match guncelleme_coz(&v, &id) {
            SetSonuc::Guncellendi { bitis } => {
                a.bitis = Some(bitis.unwrap_or(simdi + SURE_MS));
                Ok(())
            }
            SetSonuc::Yok => {
                a.uzak_id = None;
                self.abonelik_kur(account, a, simdi).await
            }
            SetSonuc::Hata(t) => Err(AppError::new(
                ErrorCode::Internal,
                format!("Bildirim aboneliği uzatılamadı ({t})."),
            )),
            SetSonuc::Olustu { .. } => Ok(()),
        }
    }

    async fn abonelik_sil(&self, account: &Account, a: &Abone) {
        if a.saglayici == Saglayici::Graph.ad() {
            if let Some(id) = &a.uzak_id {
                let yol = format!("/subscriptions/{id}");
                if let Err(e) = self
                    .graph_istek(account, reqwest::Method::DELETE, &yol, None)
                    .await
                {
                    tracing::debug!(error = %e.message, "eski Graph aboneliği silinemedi");
                }
            }
            return;
        }
        if let Some(id) = &a.uzak_id {
            let args = json!({ "destroy": [id] });
            if let Err(e) = self.cagir(account, "PushSubscription/set", args).await {
                tracing::debug!(error = %e.message, "eski abonelik silinemedi");
            }
        }
    }

    /// Aboneleri düzenler (bkz. modül belgesi). Jeton yoksa hiçbir şey yapmaz.
    pub async fn refresh(&self) -> AppResult<()> {
        self.duzenle().await.map(|_| ())
    }

    /// [`Self::refresh`]; Microsoft Graph izni beklenen (ya da Graph jetonu
    /// alınamayan) hesap kaldıysa `true` (düzenleme daha sık denenir).
    async fn duzenle(&self) -> AppResult<bool> {
        let _kilit = KILIT.lock().await;
        let Some(jeton) = self.jeton() else {
            return Ok(false);
        };
        let mut izin_bekleniyor = false;
        let mut d = self.durum_oku();
        let simdi = now_ms();

        // 0. Çekirdek kapalıyken gelmiş doğrulama kodu.
        if let Ok(Some(bekleyen)) = self.secrets.get(PENDING_KEY) {
            let _ = self.secrets.delete(PENDING_KEY);
            if let Some(Ileti::Dogrula {
                abone,
                abonelik,
                kod,
            }) = ileti_coz(&bekleyen)
            {
                if let Err(e) = self.dogrula(&mut d, &abone, abonelik, &kod).await {
                    tracing::warn!(error = %e.message, "bekleyen doğrulama uygulanamadı");
                }
                self.durum_yaz(&d);
            }
        }

        // 1. Jeton değişti: aboneler taşınır; aktarıcıda olmayan baştan açılır.
        if d.jeton.as_deref() != Some(jeton.as_str()) {
            let mut hepsi = true;
            let ids: Vec<String> = d.hesaplar.keys().cloned().collect();
            for id in ids {
                let a = d.hesaplar[&id].clone();
                match relay_guncelle(&a, Some(&jeton)).await {
                    Ok(true) => {
                        if let Some(a) = d.hesaplar.get_mut(&id) {
                            a.canlilik = simdi;
                        }
                    }
                    Ok(false) => {
                        d.hesaplar.remove(&id);
                    }
                    Err(e) => {
                        hepsi = false;
                        tracing::warn!(error = %e.message, "itme jetonu aktarıcıya taşınamadı");
                    }
                }
            }
            if hepsi {
                d.jeton = Some(jeton.clone());
            }
            self.durum_yaz(&d);
        }

        let hesaplar: Vec<Account> = self
            .store
            .accounts()?
            .into_iter()
            .filter(|a| saglayici(a).is_some())
            .collect();
        d.jmapsiz
            .retain(|id, t| simdi - *t < JMAPSIZ_MS && hesaplar.iter().any(|a| &a.id == id));
        let ids: Vec<String> = hesaplar
            .iter()
            .filter(|a| !d.jmapsiz.contains_key(&a.id))
            .map(|a| a.id.clone())
            .collect();
        let bul = |id: &str| hesaplar.iter().find(|a| a.id == id);

        for is in planla(&d, &ids, simdi) {
            let sonuc: AppResult<()> = match &is {
                Is::Sil(id) => {
                    if let Some(a) = d.hesaplar.remove(id) {
                        relay_sil(&a).await;
                    }
                    Ok(())
                }
                Is::Ac(id) => {
                    let (Some(acc), Some(s)) = (bul(id), bul(id).and_then(saglayici)) else {
                        continue;
                    };
                    // Microsoft hesabı: aktarıcıda abone açmadan önce Graph izni var mı?
                    if s == Saglayici::Graph {
                        match self.sync.tokens().graph_token(&self.secrets, acc).await {
                            Ok(Some(_)) => {}
                            // İzin yok (`graph_token` günlüğe yazdı): posta IDLE ile gelir.
                            Ok(None) => {
                                izin_bekleniyor = true;
                                continue;
                            }
                            Err(e) => {
                                tracing::warn!(error = %e.message, "Microsoft Graph jetonu alınamadı");
                                izin_bekleniyor = true;
                                continue;
                            }
                        }
                    }
                    // IMAP hesabı: aktarıcıda abone açmadan önce sunucunun JMAP'i var mı?
                    if s == Saglayici::Jmap && acc.kind == AccountKind::Imap {
                        match self.yan_istemci(acc).await {
                            Ok(_) => {}
                            Err(e) if jmap_yok(&e) => {
                                tracing::info!(
                                    "IMAP sunucusunda JMAP yok; sunucu itmesi kurulmadı"
                                );
                                d.jmapsiz.insert(id.clone(), simdi);
                                self.durum_yaz(&d);
                                continue;
                            }
                            Err(e) => {
                                tracing::warn!(error = %e, "IMAP sunucusunun JMAP ucuna ulaşılamadı");
                                continue;
                            }
                        }
                    }
                    match relay_ac(&jeton, s).await {
                        Ok(k) => {
                            let mut a = Abone {
                                saglayici: s.ad().to_owned(),
                                relay_id: k.id,
                                relay_gizli: k.gizli,
                                url: k.url,
                                uzak_id: None,
                                bitis: None,
                                dogrulandi: false,
                                canlilik: simdi,
                                istemci_durumu: k.istemci_durumu,
                            };
                            // Aktarıcı abonesi önce kaydedilir: kurulum yarıda kalırsa
                            // bir sonraki düzenleme yalnız sunucu aboneliğini kurar.
                            d.hesaplar.insert(id.clone(), a.clone());
                            d.jeton = Some(jeton.clone());
                            self.durum_yaz(&d);
                            let r = self.abonelik_kur(acc, &mut a, simdi).await;
                            d.hesaplar.insert(id.clone(), a);
                            r
                        }
                        Err(e) => Err(e),
                    }
                }
                Is::Kur(id) | Is::Uzat(id) => {
                    let (Some(acc), Some(mut a)) = (bul(id), d.hesaplar.get(id).cloned()) else {
                        continue;
                    };
                    let r = if matches!(is, Is::Kur(_)) {
                        self.abonelik_kur(acc, &mut a, simdi).await
                    } else {
                        self.uzat(acc, &mut a, simdi).await
                    };
                    d.hesaplar.insert(id.clone(), a);
                    r
                }
                Is::Canlilik(id) => {
                    let Some(a) = d.hesaplar.get(id).cloned() else {
                        continue;
                    };
                    match relay_guncelle(&a, None).await {
                        Ok(true) => {
                            if let Some(a) = d.hesaplar.get_mut(id) {
                                a.canlilik = simdi;
                            }
                            Ok(())
                        }
                        // Aktarıcı aboneyi unutmuş: eski abonelik silinir, sonraki
                        // düzenlemede baştan açılır.
                        Ok(false) => {
                            if let (Some(acc), Some(a)) = (bul(id), d.hesaplar.remove(id)) {
                                self.abonelik_sil(acc, &a).await;
                            }
                            Ok(())
                        }
                        Err(e) => Err(e),
                    }
                }
            };
            if let Err(e) = sonuc {
                tracing::warn!(error = %e.message, "itme aboneliği düzenlenemedi");
            }
            self.durum_yaz(&d);
        }
        Ok(izin_bekleniyor)
    }

    /// Sunucunun doğrulama kodunu aboneliğe verir (kilit çağırandadır).
    async fn dogrula(
        &self,
        d: &mut Durum,
        abone: &str,
        abonelik: String,
        kod: &str,
    ) -> AppResult<&'static str> {
        let Some((id, mut a)) = d
            .hesaplar
            .iter()
            .find(|(_, a)| a.relay_id == abone)
            .map(|(id, a)| (id.clone(), a.clone()))
        else {
            return Ok("abone yok");
        };
        let Some(acc) = self.store.accounts()?.into_iter().find(|x| x.id == id) else {
            return Ok("hesap yok");
        };
        let args = json!({ "update": { (abonelik.clone()): { "verificationCode": kod } } });
        let v = self.cagir(&acc, "PushSubscription/set", args).await?;
        match guncelleme_coz(&v, &abonelik) {
            SetSonuc::Guncellendi { .. } => {
                a.uzak_id = Some(abonelik);
                a.dogrulandi = true;
                d.hesaplar.insert(id, a);
                tracing::info!("sunucu bildirim aboneliği doğrulandı");
                Ok("doğrulandı")
            }
            SetSonuc::Hata(t) => Err(AppError::new(
                ErrorCode::Internal,
                format!("Bildirim aboneliği doğrulanamadı ({t})."),
            )),
            _ => Ok("abonelik yok"),
        }
    }

    /// Kabuktan gelen ileti. Dönen değer günlük içindir.
    pub async fn handle(&self, json: &str) -> AppResult<&'static str> {
        let Some(ileti) = ileti_coz(json) else {
            return Ok("tanınmadı");
        };
        match ileti {
            Ileti::Jeton => {
                self.refresh().await?;
                Ok("jeton")
            }
            Ileti::Degisti { abone } => {
                let d = self.durum_oku();
                let hesap = d
                    .hesaplar
                    .iter()
                    .find(|(_, a)| a.relay_id == abone)
                    .map(|(id, _)| id.clone());
                match hesap {
                    Some(id) if self.jmap.sync_account(&id) => Ok("eşitleniyor"),
                    Some(id) if self.sync.sync_inbox(&id) => Ok("eşitleniyor"),
                    _ => {
                        self.jmap.sync_now();
                        self.sync.sync_now();
                        Ok("tümü eşitleniyor")
                    }
                }
            }
            Ileti::Dogrula {
                abone,
                abonelik,
                kod,
            } => {
                let _kilit = KILIT.lock().await;
                let mut d = self.durum_oku();
                let r = self.dogrula(&mut d, &abone, abonelik, &kod).await;
                self.durum_yaz(&d);
                r
            }
        }
    }
}

/// IMAP hesabının sunucusundaki JMAP oturumu (IMAP kullanıcı adı ve parolasıyla).
pub async fn yan_istemci(
    secrets: &Arc<dyn SecretStore>,
    account: &Account,
) -> mh_jmap::JmapResult<mh_jmap::Client> {
    let url = imap_jmap_adresi(account)
        .ok_or_else(|| AppError::new(ErrorCode::Invalid, "Bu hesapta JMAP yan kanalı yok."))?;
    let username = account
        .imap
        .as_ref()
        .map(|c| c.username.trim().to_owned())
        .filter(|u| !u.is_empty())
        .unwrap_or_else(|| account.email.clone());
    let password = mh_sync::password_for(secrets, &account.id).await?;
    mh_jmap::Client::connect(&url, mh_jmap::Credentials::new(username, password)).await
}

/// Sunucuda JMAP yok ya da bu kimlikle açılmıyor (yeniden denemek boşuna);
/// ağ ve zaman aşımı hataları geçicidir.
pub fn jmap_yok(e: &mh_jmap::JmapError) -> bool {
    use mh_jmap::JmapError as E;
    match e {
        E::Auth | E::Protocol(_) | E::TooLarge(_) | E::Method { .. } => true,
        // Yönlendirme ve geçici sunucu hataları yeniden denenir.
        E::Status(s) => (400..500).contains(s) && *s != 408 && *s != 429,
        E::App(a) => a.code != ErrorCode::Network,
        E::Http(h) => h.is_status() || h.is_decode() || h.is_redirect(),
        E::Timeout => false,
    }
}

/// Düzenleme ve doğrulama aynı anda çalışmasın (aynı abone iki kez açılmasın).
static KILIT: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Çekirdek açıkken düzenleme döngüsü: hemen (tek seferlik çekirdek kısa
/// yaşar; JMAP oturumu eşitlemeden bağımsız açılır), sonra 6 saatte bir.
pub fn start(state: &AppState, rt: &tokio::runtime::Handle) -> tokio::task::JoinHandle<()> {
    let p = Parcalar::of(state);
    rt.spawn(async move {
        loop {
            let bekliyor = match p.duzenle().await {
                Ok(b) => b,
                Err(e) => {
                    tracing::warn!(error = %e.message, "itme aboneleri düzenlenemedi");
                    false
                }
            };
            tokio::time::sleep(sonraki_aralik(bekliyor)).await;
        }
    })
}

/// Hesap eklenince: aboneler 6 saatlik düzenlemeyi beklemeden kurulur.
pub fn tetikle(state: &AppState) {
    let p = Parcalar::of(state);
    tauri::async_runtime::spawn(async move {
        if let Err(e) = p.refresh().await {
            tracing::warn!(error = %e.message, "itme aboneleri düzenlenemedi");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn abone(uzak: Option<&str>, bitis: Option<i64>, canlilik: i64) -> Abone {
        Abone {
            saglayici: "jmap".into(),
            relay_id: "r".into(),
            relay_gizli: "g".into(),
            url: "https://relay/v1/jmap/r/k".into(),
            uzak_id: uzak.map(str::to_owned),
            bitis,
            dogrulandi: true,
            canlilik,
            istemci_durumu: None,
        }
    }

    #[test]
    fn plan_ac_kur_uzat_canlilik_sil() {
        let simdi = 100 * GUN_MS;
        let mut d = Durum::default();
        d.hesaplar.insert(
            "taze".into(),
            abone(Some("S"), Some(simdi + 5 * GUN_MS), simdi),
        );
        d.hesaplar
            .insert("kurulmamis".into(), abone(None, None, simdi));
        d.hesaplar.insert(
            "bitiyor".into(),
            abone(Some("S"), Some(simdi + GUN_MS), simdi),
        );
        d.hesaplar.insert(
            "sessiz".into(),
            abone(Some("S"), Some(simdi + 5 * GUN_MS), simdi - CANLILIK_MS),
        );
        d.hesaplar.insert(
            "gitti".into(),
            abone(Some("S"), Some(simdi + 5 * GUN_MS), simdi),
        );
        let hesaplar: Vec<String> = ["taze", "kurulmamis", "bitiyor", "sessiz", "yeni"]
            .map(String::from)
            .to_vec();
        let mut p = planla(&d, &hesaplar, simdi);
        p.sort_by_key(|i| format!("{i:?}"));
        assert_eq!(
            p,
            vec![
                Is::Ac("yeni".into()),
                Is::Canlilik("sessiz".into()),
                Is::Kur("kurulmamis".into()),
                Is::Sil("gitti".into()),
                Is::Uzat("bitiyor".into()),
            ]
        );
    }

    #[test]
    fn iletiler() {
        assert_eq!(
            ileti_coz(r#"{"t":"dogrula","a":"R","s":"S","k":"K"}"#),
            Some(Ileti::Dogrula {
                abone: "R".into(),
                abonelik: "S".into(),
                kod: "K".into()
            })
        );
        assert_eq!(
            ileti_coz(r#"{"t":"degisti","a":"R"}"#),
            Some(Ileti::Degisti { abone: "R".into() })
        );
        assert_eq!(ileti_coz(r#"{"t":"jeton"}"#), Some(Ileti::Jeton));
        assert_eq!(ileti_coz(r#"{"t":"dogrula","a":"R"}"#), None);
        assert_eq!(ileti_coz("bozuk"), None);
    }

    #[test]
    fn set_yanitlari() {
        let v = json!({"created": {"k": {"id": "P1", "expires": "2026-10-26T10:00:00Z"}}});
        assert_eq!(
            olusturma_coz(&v, "k"),
            SetSonuc::Olustu {
                id: "P1".into(),
                bitis: utc_ms("2026-10-26T10:00:00Z")
            }
        );
        let v = json!({"notCreated": {"k": {"type": "invalidProperties"}}});
        assert_eq!(
            olusturma_coz(&v, "k"),
            SetSonuc::Hata("invalidProperties".into())
        );
        let v = json!({"updated": {"P1": null}});
        assert_eq!(
            guncelleme_coz(&v, "P1"),
            SetSonuc::Guncellendi { bitis: None }
        );
        let v = json!({"notUpdated": {"P1": {"type": "notFound"}}});
        assert_eq!(guncelleme_coz(&v, "P1"), SetSonuc::Yok);
        assert_eq!(
            guncelleme_coz(&json!({}), "P1"),
            SetSonuc::Hata("yanıt yok".into())
        );
    }

    #[test]
    fn utc_tarih_gidis_donus() {
        let ms = 1_792_400_000_000;
        assert_eq!(utc_ms(&utc_tarih(ms)), Some(ms));
        assert!(utc_tarih(ms).ends_with('Z'));
    }

    #[test]
    fn durum_kasada_eski_surumle_okunur() {
        // Alanı eksik kayıt da okunur (ileride alan eklenirse).
        let d: Durum = serde_json::from_str(
            r#"{"hesaplar":{"h":{"saglayici":"jmap","relay_id":"r","relay_gizli":"g","url":"u"}}}"#,
        )
        .unwrap();
        assert_eq!(d.hesaplar["h"].uzak_id, None);
        assert!(!d.hesaplar["h"].dogrulandi);
        assert!(d.jmapsiz.is_empty());
    }

    fn imap(host: &str, auth: AuthKind) -> Account {
        Account {
            id: "a".into(),
            name: "İş".into(),
            email: "furkan@ornek.com".into(),
            display_name: "Furkan".into(),
            color: "#4C6FD8".into(),
            kind: AccountKind::Imap,
            imap: Some(mh_core::ServerConfig {
                host: host.into(),
                port: 993,
                security: mh_core::Security::Tls,
                username: "furkan".into(),
            }),
            smtp: None,
            jmap_url: None,
            signatures: Vec::new(),
            signature_new: None,
            signature_reply: None,
            created_at: 0,
            auth,
            notify: true,
        }
    }

    #[test]
    fn imap_hesabinda_jmap_ucu_imap_sunucusunda() {
        let a = imap("mail.ornek.com", AuthKind::Password);
        assert_eq!(
            imap_jmap_adresi(&a).as_deref(),
            Some("https://mail.ornek.com/.well-known/jmap")
        );
        assert_eq!(saglayici(&a), Some(Saglayici::Jmap));
        // OAuth hesabında parola yok; tanıtım ve bozuk adreste itme kurulmaz.
        assert_eq!(saglayici(&imap("imap.gmail.com", AuthKind::Google)), None);
        assert_eq!(saglayici(&imap("demo.invalid", AuthKind::Password)), None);
        assert_eq!(
            imap_jmap_adresi(&imap("kotu.com/x", AuthKind::Password)),
            None
        );
        assert_eq!(
            imap_jmap_adresi(&imap("x@kotu.com", AuthKind::Password)),
            None
        );
    }

    /// Microsoft (Office 365, Outlook.com) hesabı Graph itmesine girer;
    /// tanıtım hesabı girmez.
    #[test]
    fn microsoft_hesabi_graph_itmesine_girer() {
        assert_eq!(
            saglayici(&imap("outlook.office365.com", AuthKind::Microsoft)),
            Some(Saglayici::Graph)
        );
        assert_eq!(saglayici(&imap("demo.invalid", AuthKind::Microsoft)), None);
    }

    /// Microsoft izni beklenirken düzenleme sık denenir: izin sonradan
    /// verilince itme 6 saat beklemeden kurulur.
    #[test]
    fn izin_beklenirken_sik_denenir() {
        assert_eq!(sonraki_aralik(true), Duration::from_secs(30 * 60));
        assert_eq!(sonraki_aralik(false), Duration::from_secs(6 * 3600));
    }

    #[test]
    fn graph_abonelik_istegi() {
        let g = graph_govde("https://relay/v1/graph/r", "durum", 1_800_000_000_000);
        assert_eq!(g["changeType"], "created");
        assert_eq!(g["resource"], "me/mailFolders('inbox')/messages");
        assert_eq!(g["notificationUrl"], "https://relay/v1/graph/r");
        assert_eq!(g["clientState"], "durum");
        assert_eq!(g["expirationDateTime"], "2027-01-15T08:00:00Z");
    }

    #[test]
    fn graph_yanitlari() {
        let bitis = Some(1_800_000_000_000);
        assert_eq!(
            graph_coz(
                201,
                &json!({"id": "abc", "expirationDateTime": "2027-01-15T08:00:00Z"})
            ),
            SetSonuc::Olustu {
                id: "abc".into(),
                bitis
            }
        );
        assert_eq!(
            graph_coz(
                200,
                &json!({"expirationDateTime": "2027-01-15T08:00:00.0000000Z"})
            ),
            SetSonuc::Guncellendi { bitis }
        );
        assert_eq!(graph_coz(404, &json!({})), SetSonuc::Yok);
        assert_eq!(
            graph_coz(
                400,
                &json!({"error": {"code": "ValidationError", "message": "x"}})
            ),
            SetSonuc::Hata("ValidationError".into())
        );
        assert_eq!(graph_coz(503, &Value::Null), SetSonuc::Hata("503".into()));
    }
}
