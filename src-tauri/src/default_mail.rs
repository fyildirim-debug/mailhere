//! Varsayılan posta uygulaması: işletim sisteminin `mailto:` bağlantıları.
//!
//! Başka bir uygulamadaki e-posta bağlantısına tıklanınca sistem Mailhere'yi
//! `mailhere mailto:…` biçiminde başlatır; çalışan örnek varsa tek örnek
//! eklentisi argümanı ona iletir. İki yolda da yalnız yazma penceresi açılır
//! (ana pencere açılmaz); adres güvenilmez girdidir ve `mh_app::mailto` ile
//! ayrıştırılır. Kilitliyken bağlantı bekletilir, kilit açılınca açılır.
//!
//! Sisteme tanıtım:
//! - **Windows (kurucu):** açılışta `HKCU` altına işleyici sınıfı
//!   ([`PROG_ID`]) ve `RegisteredApplications` kaydı yazılır; Mailhere
//!   Ayarlar › Varsayılan uygulamalar'da görünür. Varsayılanı yalnız kullanıcı
//!   seçebilir (Windows korur): "Varsayılan yap" o sayfayı açar.
//! - **Windows (Microsoft Store):** protokolü paket bildirir
//!   (`msix/AppxManifest.xml` → `windows.protocol`); kayıt defterine yazılmaz.
//! - **Linux:** deb / rpm masaüstü girdisi `x-scheme-handler/mailto` bildirir
//!   (`linux/mailhere.desktop`). "Varsayılan yap" kullanıcıya özel, bu ikiliyi
//!   başlatan bir girdi yazar ([`xdg::USER_ENTRY`]; AppImage'da da çalışır) ve
//!   onu `mimeapps.list` dosyasında varsayılan yapar.

use std::ffi::OsStr;

use mh_app::state::AppState;
use mh_core::{AppError, DefaultMailState, ErrorCode};
use tauri::{AppHandle, Listener, Manager};

use crate::platform::DesktopState;

type Res<T> = Result<T, AppError>;

/// Windows'ta `mailto` işleyici sınıfının adı (`HKCU\Software\Classes`).
#[cfg_attr(not(windows), allow(dead_code))]
pub const PROG_ID: &str = "Mailhere.Url.mailto";

/// Argüman olarak kabul edilen en uzun adres (bayt).
const ARG_MAX: usize = 64 * 1024;

/// Argümanlardaki ilk `mailto:` adresi (program adı verilmez).
pub fn mailto_arg<I, S>(args: I) -> Option<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    args.into_iter().find_map(|a| {
        let text = a.as_ref().to_str()?;
        (text.len() <= ARG_MAX && mh_app::mailto::is_mailto(text)).then(|| text.to_owned())
    })
}

/// Bağlantı gelince ne yapılır.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plan {
    /// Yazma penceresi açılır.
    Compose,
    /// Kilit ekranı gösterilir; bağlantı kilit açılınca açılır.
    Unlock,
    /// Çekirdek yok (açılış başarısız): hiçbir şey yapılmaz.
    Ignore,
}

/// `core`: çekirdek çalışıyor; `locked`: parola bekleniyor (çekirdek kapalı ya
/// da yalnız arayüz kilitli).
pub fn plan(core: bool, locked: bool) -> Plan {
    match (core, locked) {
        (_, true) => Plan::Unlock,
        (true, false) => Plan::Compose,
        (false, false) => Plan::Ignore,
    }
}

/// Bağlantıyı açar: yazma penceresi, ya da kilitliyse kilit ekranı (bağlantı
/// kilit açılınca açılmak üzere bekler; yalnız sonuncusu tutulur).
pub fn open(app: &AppHandle, url: &str) {
    let core = app.try_state::<AppState>().is_some();
    let locked = mh_app::lock::is_locked(app) || mh_app::lock::ui_locked(app);
    match plan(core, locked) {
        Plan::Compose => compose(app, url),
        Plan::Unlock => {
            if let Some(state) = app.try_state::<DesktopState>() {
                *state.pending_mailto.lock().unwrap() = Some(url.to_owned());
            }
            crate::windows::show_main(app);
        }
        Plan::Ignore => {}
    }
}

fn compose(app: &AppHandle, url: &str) {
    let prefill = mh_app::mailto::prefill(url);
    let app = app.clone();
    // Pencere, olay işleyicisinin dışında kurulur (tepsi menüsündeki gibi).
    tauri::async_runtime::spawn(async move {
        if let Err(e) = crate::windows::open_compose(&app, &prefill) {
            tracing::warn!(error = %e, "yazma penceresi açılamadı");
        }
    });
}

/// Kilit açıldıysa bekleyen bağlantıyı açar.
fn flush(app: &AppHandle) {
    let core = app.try_state::<AppState>().is_some();
    let locked = mh_app::lock::is_locked(app) || mh_app::lock::ui_locked(app);
    if plan(core, locked) != Plan::Compose {
        return;
    }
    let pending = app
        .try_state::<DesktopState>()
        .and_then(|s| s.pending_mailto.lock().unwrap().take());
    if let Some(url) = pending {
        compose(app, &url);
    }
}

/// Açılışta: sisteme tanıtım tazelenir (Windows kaydı, Linux'ta kullanıcının
/// girdisindeki yol) ve kilit olayı dinlenir.
pub fn init(app: &AppHandle) {
    #[cfg(windows)]
    if !crate::msix::packaged() {
        match std::env::current_exe() {
            Ok(exe) => {
                if let Err(e) = win::register(&exe) {
                    tracing::warn!(error = %e, "posta işleyicisi kaydı yazılamadı");
                }
            }
            Err(e) => tracing::warn!(error = %e, "çalışan dosyanın yolu okunamadı"),
        }
    }
    #[cfg(target_os = "linux")]
    if let Err(e) = linux::refresh() {
        tracing::warn!(error = %e, "posta işleyicisi girdisi tazelenemedi");
    }
    let handle = app.clone();
    app.listen_any(mh_core::events::LOCK, move |_| flush(&handle));
}

#[cfg(not(any(windows, target_os = "linux")))]
fn unavailable() -> AppError {
    AppError::new(
        ErrorCode::Invalid,
        "Varsayılan posta uygulaması bu sistemde ayarlanamıyor.",
    )
}

/// Mailhere varsayılan posta uygulaması mı.
#[tauri::command]
pub async fn default_mail_get() -> Res<DefaultMailState> {
    #[cfg(windows)]
    {
        Ok(DefaultMailState {
            is_default: win::is_default(),
            via_settings: true,
        })
    }
    #[cfg(target_os = "linux")]
    {
        Ok(DefaultMailState {
            is_default: linux::is_default(),
            via_settings: false,
        })
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        Err(unavailable())
    }
}

/// Mailhere'yi varsayılan posta uygulaması yapar. Linux'ta doğrudan; Windows'ta
/// sistemin "Varsayılan uygulamalar" sayfası açılır, seçimi kullanıcı yapar.
/// Son durumu döner.
#[tauri::command]
pub async fn default_mail_set(app: AppHandle) -> Res<DefaultMailState> {
    #[cfg(windows)]
    {
        use tauri_plugin_opener::OpenerExt;
        let uri = registry::settings_uri(win::aumid().as_deref());
        app.opener().open_url(uri, None::<&str>).map_err(|e| {
            tracing::warn!(error = %e, "varsayılan uygulamalar sayfası açılamadı");
            AppError::new(
                ErrorCode::Internal,
                "Windows ayarları açılamadı. Ayarlar › Uygulamalar › Varsayılan uygulamalar'dan Mailhere'yi seç.",
            )
        })?;
    }
    #[cfg(target_os = "linux")]
    {
        let _ = &app;
        linux::set_default().map_err(|e| {
            tracing::warn!(error = %e, "varsayılan posta uygulaması yazılamadı");
            AppError::new(
                ErrorCode::Internal,
                "Varsayılan posta uygulaması ayarlanamadı. Sistem ayarlarından Mailhere'yi seçebilirsin.",
            )
        })?;
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = &app;
    }
    default_mail_get().await
}

// ------------------------------------------------------------------ Linux (XDG)

/// Masaüstü girdisi ve `mimeapps.list` biçimi. Biçim işlevleri her sistemde
/// birim testlidir; yalnız Linux kullanır.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub mod xdg {
    use std::path::Path;

    use crate::autostart::xdg::{entry_path, exec_arg};

    /// `mailto:` bağlantılarının türü.
    pub const MIME: &str = "x-scheme-handler/mailto";
    /// Kullanıcıya özel girdinin kimliği (`~/.local/share/applications/`).
    pub const USER_ENTRY: &str = "mailhere-mailto.desktop";
    /// Paketin (deb / rpm) kurduğu girdinin kimliği.
    pub const PACKAGE_ENTRY: &str = "Mailhere.desktop";

    /// Kullanıcıya özel girdinin içeriği: bu ikiliyi adresle başlatır,
    /// uygulama menüsünde görünmez. Yol yazılamıyorsa `None`.
    pub fn desktop_entry(exe: &Path) -> Option<String> {
        let exe = entry_path(exe)?;
        Some(format!(
            "[Desktop Entry]\n\
             Type=Application\n\
             Version=1.0\n\
             Name=Mailhere\n\
             Comment=Write an email\n\
             Comment[tr]=E-posta yaz\n\
             Exec={} %u\n\
             Icon=mailhere\n\
             Terminal=false\n\
             NoDisplay=true\n\
             MimeType={MIME};\n",
            exec_arg(exe),
        ))
    }

    /// Girdi kimliği Mailhere'nin mi (paketin ya da kullanıcının girdisi).
    pub fn is_ours(id: &str) -> bool {
        id.eq_ignore_ascii_case(PACKAGE_ENTRY) || id == USER_ENTRY
    }

    const DEFAULTS: &str = "[Default Applications]";

    /// Satır `mime=…` ise değeri.
    fn value_of<'a>(line: &'a str, mime: &str) -> Option<&'a str> {
        let (key, value) = line.split_once('=')?;
        (key.trim() == mime).then(|| value.trim())
    }

    /// `mimeapps.list` içeriğinde türün varsayılan uygulaması (ilk girdi).
    pub fn default_for<'a>(content: &'a str, mime: &str) -> Option<&'a str> {
        let mut in_group = false;
        for line in content.lines() {
            let line = line.trim();
            if line.starts_with('[') {
                in_group = line == DEFAULTS;
            } else if in_group {
                if let Some(value) = value_of(line, mime) {
                    return value.split(';').map(str::trim).find(|id| !id.is_empty());
                }
            }
        }
        None
    }

    /// Türün varsayılanı `id` yapılmış `mimeapps.list` içeriği; öteki satırlar
    /// korunur.
    pub fn with_default(content: &str, mime: &str, id: &str) -> String {
        let entry = format!("{mime}={id}");
        let mut out: Vec<&str> = Vec::new();
        let (mut in_group, mut saw_group, mut done) = (false, false, false);
        // Grubun son dolu satırından sonrası (eklenecek yer).
        let mut group_end = 0;
        for line in content.lines() {
            let bare = line.trim_end_matches('\r');
            if bare.trim_start().starts_with('[') {
                in_group = bare.trim() == DEFAULTS;
                saw_group |= in_group;
            } else if in_group && value_of(bare, mime).is_some() {
                if !done {
                    out.push(&entry);
                    done = true;
                    group_end = out.len();
                }
                continue;
            }
            out.push(bare);
            if in_group && !bare.trim().is_empty() {
                group_end = out.len();
            }
        }
        if !done && saw_group {
            out.insert(group_end, &entry);
        } else if !done {
            if !out.is_empty() {
                out.push("");
            }
            out.push(DEFAULTS);
            out.push(&entry);
        }
        let mut text = out.join("\n");
        text.push('\n');
        text
    }
}

// ------------------------------------------------------------------ Windows

/// Kayıt defteri değerleri. Biçim işlevleri her sistemde birim testlidir.
#[cfg_attr(not(windows), allow(dead_code))]
pub mod registry {
    use std::path::Path;

    /// `RegisteredApplications` altındaki ad (Varsayılan uygulamalar sayfası
    /// bağlantısında da geçer).
    pub const REGISTERED_NAME: &str = "Mailhere";

    /// `shell\open\command` değeri: tırnaklı yol + tırnaklı adres.
    pub fn open_command(exe: &Path) -> String {
        format!("\"{}\" \"%1\"", exe.display())
    }

    /// Varsayılan uygulamalar sayfasının adresi; `aumid` Mağaza paketinde
    /// uygulamanın kimliğidir.
    pub fn settings_uri(aumid: Option<&str>) -> String {
        const PAGE: &str = "ms-settings:defaultapps";
        match aumid {
            None => format!("{PAGE}?registeredAppUser={REGISTERED_NAME}"),
            Some(id)
                if !id.is_empty()
                    && id.chars().all(|c| {
                        c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '!')
                    }) =>
            {
                format!("{PAGE}?registeredAUMID={id}")
            }
            Some(_) => PAGE.to_owned(),
        }
    }
}

// ------------------------------------------------------------------ Linux çalışma zamanı

#[cfg(target_os = "linux")]
mod linux {
    use std::io;
    use std::path::PathBuf;

    use super::xdg::{self, MIME, USER_ENTRY};

    fn home_dir(var: &str, fallback: &str) -> Option<PathBuf> {
        std::env::var_os(var)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(PathBuf::from)
                    .filter(|p| p.is_absolute())
                    .map(|h| h.join(fallback))
            })
    }

    fn config_home() -> io::Result<PathBuf> {
        home_dir("XDG_CONFIG_HOME", ".config").ok_or_else(|| io::Error::other("ev dizini yok"))
    }

    fn user_entry() -> io::Result<PathBuf> {
        home_dir("XDG_DATA_HOME", ".local/share")
            .map(|d| d.join("applications").join(USER_ENTRY))
            .ok_or_else(|| io::Error::other("ev dizini yok"))
    }

    /// Kullanıcının `mimeapps.list` dosyaları, öncelik sırasıyla: masaüstüne
    /// özgü olanlar (`kde-mimeapps.list` …), sonra genel dosya (son öğe).
    fn mimeapps() -> io::Result<Vec<PathBuf>> {
        let dir = config_home()?;
        let desktops = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
        let mut files: Vec<PathBuf> = desktops
            .split(':')
            .map(|d| d.trim().to_ascii_lowercase())
            .filter(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
            .map(|d| dir.join(format!("{d}-mimeapps.list")))
            .collect();
        files.push(dir.join("mimeapps.list"));
        Ok(files)
    }

    pub fn is_default() -> bool {
        let Ok(files) = mimeapps() else {
            return false;
        };
        files
            .iter()
            .filter_map(|f| std::fs::read_to_string(f).ok())
            .find_map(|c| xdg::default_for(&c, MIME).map(xdg::is_ours))
            .unwrap_or(false)
    }

    fn write(path: &std::path::Path, content: &str) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        // Yarım yazılmış dosya kalmasın: yanına yaz, üstüne taşı.
        let tmp = path.with_extension("mailhere-tmp");
        std::fs::write(&tmp, content)?;
        std::fs::rename(&tmp, path)
    }

    fn entry_content() -> io::Result<String> {
        let exe = crate::autostart::current_launch_path()?;
        xdg::desktop_entry(&exe)
            .ok_or_else(|| io::Error::other("yol masaüstü girdisine yazılamıyor"))
    }

    pub fn set_default() -> io::Result<()> {
        write(&user_entry()?, &entry_content()?)?;
        let files = mimeapps()?;
        let (general, specific) = files.split_last().expect("genel dosya hep var");
        // Masaüstüne özgü dosya türü zaten başka uygulamaya veriyorsa o önceliklidir.
        for file in specific {
            if let Ok(content) = std::fs::read_to_string(file) {
                if xdg::default_for(&content, MIME).is_some() {
                    write(file, &xdg::with_default(&content, MIME, USER_ENTRY))?;
                }
            }
        }
        let content = match std::fs::read_to_string(general) {
            Ok(c) => c,
            Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e),
        };
        write(general, &xdg::with_default(&content, MIME, USER_ENTRY))
    }

    /// Kullanıcının girdisi varsa yolunu tazeler (taşınan AppImage).
    pub fn refresh() -> io::Result<()> {
        let path = user_entry()?;
        let Ok(current) = std::fs::read_to_string(&path) else {
            return Ok(());
        };
        let wanted = entry_content()?;
        if current != wanted {
            write(&path, &wanted)?;
        }
        Ok(())
    }
}

// ------------------------------------------------------------------ Windows çalışma zamanı

#[cfg(windows)]
mod win {
    use std::io;
    use std::path::Path;

    use windows_registry::CURRENT_USER;

    use super::registry::{open_command, REGISTERED_NAME};
    use super::PROG_ID;

    const CAPABILITIES: &str = r"Software\Mailhere\Capabilities";
    const REGISTERED: &str = r"Software\RegisteredApplications";
    /// Kullanıcının `mailto` seçimi; yeni Windows sürümleri ilkini yazar.
    const CHOICES: [&str; 2] = [
        r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\mailto\UserChoiceLatest\ProgId",
        r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\mailto\UserChoice",
    ];

    fn win(e: impl std::fmt::Display) -> io::Error {
        io::Error::other(e.to_string())
    }

    /// İşleyici sınıfını ve `RegisteredApplications` kaydını yazar (yol her
    /// açılışta tazelenir). Varsayılanı değiştirmez.
    pub fn register(exe: &Path) -> io::Result<()> {
        let class = format!(r"Software\Classes\{PROG_ID}");
        let key = CURRENT_USER.create(&class).map_err(win)?;
        key.set_string("", "Mailhere").map_err(win)?;
        key.set_string("URL Protocol", "").map_err(win)?;
        CURRENT_USER
            .create(format!(r"{class}\DefaultIcon"))
            .and_then(|k| k.set_string("", format!("\"{}\",0", exe.display())))
            .map_err(win)?;
        CURRENT_USER
            .create(format!(r"{class}\shell\open\command"))
            .and_then(|k| k.set_string("", open_command(exe)))
            .map_err(win)?;
        let caps = CURRENT_USER.create(CAPABILITIES).map_err(win)?;
        caps.set_string("ApplicationName", "Mailhere")
            .map_err(win)?;
        caps.set_string(
            "ApplicationDescription",
            "Hızlı, sakin, klavyeyle yönetilen e-posta istemcisi",
        )
        .map_err(win)?;
        CURRENT_USER
            .create(format!(r"{CAPABILITIES}\URLAssociations"))
            .and_then(|k| k.set_string("mailto", PROG_ID))
            .map_err(win)?;
        CURRENT_USER
            .create(REGISTERED)
            .and_then(|k| k.set_string(REGISTERED_NAME, CAPABILITIES))
            .map_err(win)
    }

    /// Kullanıcının `mailto` için seçtiği işleyici sınıfı.
    fn chosen() -> Option<String> {
        CHOICES.iter().find_map(|path| {
            CURRENT_USER
                .open(path)
                .and_then(|k| k.get_string("ProgId"))
                .ok()
                .filter(|id| !id.is_empty())
        })
    }

    /// Mağaza paketinde bu uygulamanın kimliği (`<paket ailesi>!<uygulama>`).
    pub fn aumid() -> Option<String> {
        use windows_sys::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, ERROR_SUCCESS};
        use windows_sys::Win32::Storage::Packaging::Appx::GetCurrentApplicationUserModelId;

        if !crate::msix::packaged() {
            return None;
        }
        let mut len = 0u32;
        // SAFETY: uzunluk göstericisi geçerli; ara bellek verilmediği için
        // işlev yalnız gereken uzunluğu yazar.
        let rc = unsafe { GetCurrentApplicationUserModelId(&mut len, std::ptr::null_mut()) };
        if rc != ERROR_INSUFFICIENT_BUFFER || len == 0 {
            return None;
        }
        let mut buf = vec![0u16; len as usize];
        // SAFETY: ara bellek `len` UTF-16 birimi tutar ve çağrı boyunca yaşar.
        let rc = unsafe { GetCurrentApplicationUserModelId(&mut len, buf.as_mut_ptr()) };
        if rc != ERROR_SUCCESS {
            return None;
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16(&buf[..end])
            .ok()
            .filter(|s| !s.is_empty())
    }

    pub fn is_default() -> bool {
        let Some(chosen) = chosen() else {
            return false;
        };
        match aumid() {
            // Mağaza paketi: sınıf adını sistem üretir; sahibi uygulama kimliğinden anlaşılır.
            Some(me) => CURRENT_USER
                .open(format!(r"Software\Classes\{chosen}\Application"))
                .and_then(|k| k.get_string("AppUserModelID"))
                .is_ok_and(|owner| owner.eq_ignore_ascii_case(&me)),
            None => chosen.eq_ignore_ascii_case(PROG_ID),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn kayit_yazilir_ve_okunur() {
            let exe = Path::new(r"C:\Mailhere Test\mailhere.exe");
            register(exe).unwrap();
            let command = CURRENT_USER
                .open(format!(r"Software\Classes\{PROG_ID}\shell\open\command"))
                .and_then(|k| k.get_string(""))
                .unwrap();
            assert_eq!(command, open_command(exe));
            let caps = CURRENT_USER
                .open(REGISTERED)
                .and_then(|k| k.get_string(REGISTERED_NAME))
                .unwrap();
            assert_eq!(caps, CAPABILITIES);
            let prog = CURRENT_USER
                .open(format!(r"{CAPABILITIES}\URLAssociations"))
                .and_then(|k| k.get_string("mailto"))
                .unwrap();
            assert_eq!(prog, PROG_ID);
            // İkinci yazım aynı sonucu verir (her açılışta çağrılır).
            register(exe).unwrap();
            // Sınama koşucusunda iz kalmasın.
            let _ = CURRENT_USER.remove_tree(format!(r"Software\Classes\{PROG_ID}"));
            let _ = CURRENT_USER.remove_tree(r"Software\Mailhere");
            if let Ok(k) = CURRENT_USER.create(REGISTERED) {
                let _ = k.remove_value(REGISTERED_NAME);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn argumanlardan_mailto_adresi_secilir() {
        assert_eq!(
            mailto_arg(["mailto:ayse@ornek.com?subject=Selam"]),
            Some("mailto:ayse@ornek.com?subject=Selam".to_owned())
        );
        // Başka argümanların arasında, şema büyük harfle.
        assert_eq!(
            mailto_arg(["--tepside", "MAILTO:a@b.co", "mailto:c@d.co"]),
            Some("MAILTO:a@b.co".to_owned())
        );
        assert_eq!(mailto_arg(["--tepside"]), None);
        assert_eq!(mailto_arg(["https://ornek.com/mailto:x"]), None);
        assert_eq!(mailto_arg(Vec::<String>::new()), None);
        // Aşırı uzun argüman alınmaz.
        let uzun = format!("mailto:a@b.co?body={}", "x".repeat(70_000));
        assert_eq!(mailto_arg([uzun]), None);
    }

    #[test]
    fn kilitliyken_baglanti_bekler() {
        assert_eq!(plan(true, false), Plan::Compose);
        assert_eq!(plan(true, true), Plan::Unlock);
        assert_eq!(plan(false, true), Plan::Unlock);
        assert_eq!(plan(false, false), Plan::Ignore);
    }

    #[test]
    fn kullanici_girdisi_adresi_arguman_olarak_alir() {
        let entry = xdg::desktop_entry(Path::new("/opt/Mail here/Mailhere.AppImage")).unwrap();
        assert!(entry.starts_with("[Desktop Entry]\n"), "{entry}");
        assert!(
            entry.contains("\nExec=\"/opt/Mail here/Mailhere.AppImage\" %u\n"),
            "{entry}"
        );
        assert!(entry.contains("\nMimeType=x-scheme-handler/mailto;\n"));
        assert!(entry.contains("\nNoDisplay=true\n"));
        assert!(entry.contains("\nName=Mailhere\n"));
        assert!(entry.contains("\nType=Application\n"));
        // Yoldaki `%` alan kodu sanılmaz.
        let entry = xdg::desktop_entry(Path::new("/a/%u/mailhere")).unwrap();
        assert!(entry.contains("\nExec=\"/a/%%u/mailhere\" %u\n"), "{entry}");
        // Satır sonu taşıyan yol yazılmaz.
        assert_eq!(xdg::desktop_entry(Path::new("/a\nb/mailhere")), None);
    }

    #[test]
    fn varsayilan_mimeapps_listesinden_okunur() {
        let liste = "[Added Associations]\n\
                     x-scheme-handler/mailto=baska.desktop;\n\
                     \n\
                     [Default Applications]\n\
                     text/html=tarayici.desktop\n\
                     x-scheme-handler/mailto = Mailhere.desktop;baska.desktop;\r\n";
        assert_eq!(xdg::default_for(liste, xdg::MIME), Some("Mailhere.desktop"));
        assert_eq!(
            xdg::default_for(liste, "text/html"),
            Some("tarayici.desktop")
        );
        assert_eq!(xdg::default_for(liste, "text/plain"), None);
        // Yalnız "Added Associations" varsayılan sayılmaz.
        assert_eq!(
            xdg::default_for(
                "[Added Associations]\nx-scheme-handler/mailto=a.desktop\n",
                xdg::MIME
            ),
            None
        );
        assert_eq!(xdg::default_for("", xdg::MIME), None);
        assert!(xdg::is_ours("Mailhere.desktop"));
        assert!(xdg::is_ours("mailhere.desktop"));
        assert!(xdg::is_ours(xdg::USER_ENTRY));
        assert!(!xdg::is_ours("thunderbird.desktop"));
        assert!(!xdg::is_ours("mailhere-baska.desktop"));
    }

    #[test]
    fn varsayilan_yazilirken_oteki_satirlar_korunur() {
        // Dosya boş: grup eklenir.
        assert_eq!(
            xdg::with_default("", xdg::MIME, xdg::USER_ENTRY),
            "[Default Applications]\nx-scheme-handler/mailto=mailhere-mailto.desktop\n"
        );
        // Grup var, anahtar yok: grubun sonuna eklenir.
        let once = "[Default Applications]\ntext/html=tarayici.desktop\n\n[Added Associations]\ntext/html=x.desktop;\n";
        let sonra = xdg::with_default(once, xdg::MIME, xdg::USER_ENTRY);
        assert_eq!(
            sonra,
            "[Default Applications]\ntext/html=tarayici.desktop\nx-scheme-handler/mailto=mailhere-mailto.desktop\n\n[Added Associations]\ntext/html=x.desktop;\n"
        );
        assert_eq!(xdg::default_for(&sonra, xdg::MIME), Some(xdg::USER_ENTRY));
        assert_eq!(
            xdg::default_for(&sonra, "text/html"),
            Some("tarayici.desktop")
        );
        // Anahtar var: yerinde değişir, yinelenen satır kalmaz.
        let once = "[Default Applications]\nx-scheme-handler/mailto=baska.desktop;\ntext/html=t.desktop\nx-scheme-handler/mailto=eski.desktop\n";
        assert_eq!(
            xdg::with_default(once, xdg::MIME, xdg::USER_ENTRY),
            "[Default Applications]\nx-scheme-handler/mailto=mailhere-mailto.desktop\ntext/html=t.desktop\n"
        );
        // Grup yok: sona eklenir, öncesi korunur.
        assert_eq!(
            xdg::with_default("[Added Associations]\na/b=c.desktop;", xdg::MIME, "x.desktop"),
            "[Added Associations]\na/b=c.desktop;\n\n[Default Applications]\nx-scheme-handler/mailto=x.desktop\n"
        );
        // İki kez yazmak aynı sonucu verir.
        let bir = xdg::with_default(once, xdg::MIME, xdg::USER_ENTRY);
        assert_eq!(xdg::with_default(&bir, xdg::MIME, xdg::USER_ENTRY), bir);
    }

    #[test]
    fn windows_komutu_ve_ayar_adresi() {
        assert_eq!(
            registry::open_command(Path::new(
                r"C:\Users\Ayşe Demir\AppData\Local\Mailhere\mailhere.exe"
            )),
            "\"C:\\Users\\Ayşe Demir\\AppData\\Local\\Mailhere\\mailhere.exe\" \"%1\""
        );
        assert_eq!(
            registry::settings_uri(None),
            "ms-settings:defaultapps?registeredAppUser=Mailhere"
        );
        assert_eq!(
            registry::settings_uri(Some("ArnexLab.Mailhere_abc123!Mailhere")),
            "ms-settings:defaultapps?registeredAUMID=ArnexLab.Mailhere_abc123!Mailhere"
        );
        // Beklenmeyen karakter taşıyan kimlik adrese girmez.
        assert_eq!(
            registry::settings_uri(Some("a&b=c")),
            "ms-settings:defaultapps"
        );
    }
}
