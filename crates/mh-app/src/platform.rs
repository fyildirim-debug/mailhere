//! Kabuğa özgü işlerin sözleşmesi.
//!
//! Ortak komutlar pencere, tepsi, bildirim kartı ya da dosya penceresine
//! doğrudan dokunmaz; `state.platform` üzerinden kabuğa sorar. Masaüstü
//! (`src-tauri/src/platform.rs`) kartı, tepsiyi ve pencereleri; Android
//! (`mailheremobile`) sistem bildirimini, tek pencereyi ve paylaşımı bağlar.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

use mh_core::{AppError, AppResult, ComposePrefill, MessageId, NotifyEvent, Settings};
use tauri::{AppHandle, WebviewWindow};

/// Trait nesnesinden dönen eşzamansız sonuç.
pub type BoxFut<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// İşletim sisteminin kendi penceresinde sorulacak onay (arayüzde çalışan
/// bir betik bu adımı atlayamaz).
#[derive(Debug, Clone)]
pub struct Confirm {
    pub title: &'static str,
    pub message: String,
    /// Onay ve vazgeçme düğmelerinin metni.
    pub ok: &'static str,
    pub cancel: &'static str,
}

pub trait Platform: Send + Sync + 'static {
    /// Yeni posta ya da hatırlatma: masaüstünde köşe kartı ya da sistem
    /// bildirimi (`settings.native_notifications`), Android'de sistem bildirimi.
    fn notify(&self, app: &AppHandle, ev: NotifyEvent, settings: &Settings);

    /// Okunmamış sayısı değişmiş olabilir (tepsi ipucu, rozet).
    fn counts_changed(&self, app: &AppHandle);

    /// Sunucu yeni veri haber verdi (IDLE, anlık akış): cihaz eşitleme ve
    /// bildirim bitene dek kısa süre uyanık tutulur. Android'de ekran
    /// kapalıyken işlemci aksi hâlde işi bitirmeden uykuya döner; masaüstünde
    /// gerekmez (varsayılan hiçbir şey yapmaz).
    fn keep_awake(&self, _app: &AppHandle) {}

    /// Bildirimler sessize alındı: açık kart varsa kapanır.
    fn muted(&self, app: &AppHandle);

    /// Ana pencereyi öne alır; `id` verilmişse o postayı açar.
    fn open_main(&self, app: &AppHandle, id: Option<MessageId>);

    /// Hızlı okuma penceresi (Android: ana pencerede açılır).
    fn open_quick(&self, app: &AppHandle, id: MessageId) -> AppResult<()>;

    /// Yazma penceresi (Android: ana pencerede yazma yığını).
    fn open_compose(&self, app: &AppHandle, prefill: &ComposePrefill) -> AppResult<()>;

    /// Dış bağlantıyı (http/https/mailto) varsayılan uygulamayla açar.
    /// Masaüstü kabuğu AppImage ortamını çocuk süreçten arındırır.
    fn open_url(&self, app: &AppHandle, url: &str) -> Result<(), String> {
        use tauri_plugin_opener::OpenerExt;
        app.opener()
            .open_url(url, None::<&str>)
            .map_err(|e| e.to_string())
    }

    /// Diske yazılmış dosyayı varsayılan uygulamasıyla açar; `direct` değilse
    /// (izin listesi dışı tür) yalnız klasöründe gösterir.
    fn open_file(&self, app: &AppHandle, path: &Path, mime: &str, direct: bool) -> AppResult<()>;

    /// Kaydet penceresi: kullanıcının seçtiği yere yazar ve yolu döner;
    /// vazgeçilirse `None`. `suggested` önerilen dosya adıdır (uzantı korunur).
    fn save_file<'a>(
        &'a self,
        window: &'a WebviewWindow,
        suggested: &'a str,
        bytes: Vec<u8>,
    ) -> BoxFut<'a, AppResult<Option<String>>>;

    /// Dosya seçme penceresi: ek olarak kabul edilecek yerel dosya yolları.
    fn pick_files<'a>(&'a self, window: &'a WebviewWindow) -> BoxFut<'a, AppResult<Vec<PathBuf>>>;

    /// İşletim sisteminin onay penceresi; onaylandıysa `true`.
    fn confirm<'a>(
        &'a self,
        window: &'a WebviewWindow,
        req: Confirm,
    ) -> BoxFut<'a, AppResult<bool>>;

    /// Metni sistem panosuna yazar (yeni postadaki doğrulama kodu,
    /// `Settings::otp_auto_copy`); yazıldıysa `true`. Varsayılanı panoya
    /// dokunmaz: pano kabuğa özgüdür (GTK / Windows panosu, Android
    /// `ClipboardManager`).
    fn copy_text(&self, _app: &AppHandle, _text: &str) -> bool {
        false
    }

    /// Açılış başarısız: sorunu ve çözümü gösterir, uygulamayı kapatır.
    fn fatal(&self, app: &AppHandle, e: &AppError);

    /// Çekirdek açılmak üzere (`setup_core` başı): olağan açılışta ve parola
    /// kilidi açılınca. Android bu anda etkinliksiz çekirdeği durdurur.
    fn core_starting(&self, _app: &AppHandle) {}

    /// Çekirdek açıldı ve eşitleme başladı (`setup_core` sonu): kabuk tepsi
    /// sayacını yeniler, bekleyen bildirim eylemlerini uygular vb.
    fn core_ready(&self, _app: &AppHandle) {}

    /// Çekirdek açılamadı (`fatal`dan hemen önce): kabuk tuttuğu kapıyı bırakır.
    fn core_failed(&self, _app: &AppHandle) {}

    /// Uygulamayı yeniden başlatır (yerel veri sıfırlanınca). Masaüstü
    /// süreci yeniden açar; Android'de süreç kapanır, kullanıcı yeniden açar.
    /// Varsayılanı yok: `AppHandle::restart`/`exit` tepsi ve menü kodunu
    /// bağlar; ortak katmanın test ikilisinde (Windows'ta Common Controls v6
    /// manifesti olmadan) bu kod açılışta yüklenemez.
    fn restart(&self, app: &AppHandle);
}
