//! Mailhere eşitleme: hesap ayarı keşfi, IMAP bağlantısı, kutu eşitleme,
//! IDLE ile anlık bildirim ve sunucu işlemleri.

mod checked;
mod conn;
mod credentials;
pub mod discover;
mod engine;
mod error;
mod mailbox;
pub mod mutf7;
mod roles;
mod secrets;
pub mod tls;

use mh_core::{Account, MessageSummary, OutboxEvent, SyncStatus};

pub use conn::{
    connect, connect_with, is_local, test_login, test_login_with, tls_config, ImapSession,
    ImapStream,
};
pub use credentials::{
    credentials_for, oauth_secret_key, token_rejected, Credentials, ProviderResolver,
    TokenProvider, GRAPH_SCOPES,
};
pub use discover::discover;
pub use engine::{assign_roles, fetch_body, is_syncable, Assigned, Listed, SyncManager};
pub use error::{SyncError, SyncResult};
pub use mailbox::{fetch_older, sync_mailbox, uid_set, MailboxOutcome, OlderOutcome, OLDER_BATCH};
pub use secrets::{password_for, MemorySecrets, SecretStore};

/// Arka uçtan arayüze giden olaylar. Kabuk (`src-tauri`) bunları pencerelere
/// iletir; testler kaydeder.
pub trait EventSink: Send + Sync + 'static {
    /// Hesabın eşitleme durumu değişti.
    fn sync_status(&self, status: SyncStatus);
    /// Bu kutuların içeriği değişti.
    fn changed(&self, mailbox_ids: Vec<String>);
    /// Gelen kutusuna yeni, okunmamış postalar geldi (bildirim kararı için).
    fn new_mail(&self, account: &Account, messages: Vec<MessageSummary>);
    /// Giden kutusundaki bir postanın sonucu.
    fn outbox(&self, _event: OutboxEvent) {}
    /// Sunucu yeni veri haber verdi (IDLE, anlık akış); ardından eşitleme ve
    /// bildirim gelecek. Telefonda ekran kapalıyken işlemci bu iş bitmeden
    /// uykuya dönmesin diye kabuk cihazı kısa süre uyanık tutar. Varsayılanı
    /// hiçbir şey yapmaz.
    fn keep_awake(&self) {}
}
