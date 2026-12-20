//! İşletim sistemi anahtar zinciri (Linux: Secret Service, Windows: Kimlik
//! Bilgisi Yöneticisi). Hizmet adı "Mailhere", kullanıcı adı hesap kimliği.
//! Veritabanı anahtarı da aynı depoda, `db-key` adıyla durur
//! (`mh_app::state::DbKeyVault`).

use mh_core::{AppError, AppResult, ErrorCode};
use mh_sync::SecretStore;

const SERVICE: &str = "Mailhere";

#[cfg(any(windows, test))]
mod windows_tokens;

struct Native;

pub fn keyring_store() -> impl SecretStore {
    #[cfg(windows)]
    {
        windows_tokens::WindowsTokens::new(Native)
    }
    #[cfg(not(windows))]
    Native
}

fn entry(account_id: &str) -> AppResult<keyring::Entry> {
    keyring::Entry::new(SERVICE, account_id).map_err(keyring_err)
}

fn keyring_err(e: keyring::Error) -> AppError {
    // Bazı hata türleri ham veriyi taşır. Serbest hata metnini günlüğe alma.
    let kind = match e {
        keyring::Error::TooLong(..) => "TooLong",
        keyring::Error::NoStorageAccess(..) => "NoStorageAccess",
        keyring::Error::PlatformFailure(..) => "PlatformFailure",
        keyring::Error::BadEncoding(..) => "BadEncoding",
        _ => "Other",
    };
    tracing::warn!(kind, "anahtar zinciri hatası");
    if matches!(e, keyring::Error::TooLong(..)) {
        return AppError::new(
            ErrorCode::Keyring,
            "Giriş bilgisi güvenli depoya sığmadı. Mailhere’i güncelleyip yeniden giriş yap.",
        );
    }
    AppError::new(
        ErrorCode::Keyring,
        "İşletim sisteminin anahtar zincirine erişilemedi. Anahtar zinciri hizmetinin açık olduğunu denetle.",
    )
}

impl SecretStore for Native {
    fn get(&self, account_id: &str) -> AppResult<Option<String>> {
        match entry(account_id)?.get_password() {
            Ok(p) => Ok(Some(p)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(keyring_err(e)),
        }
    }

    fn set(&self, account_id: &str, secret: &str) -> AppResult<()> {
        entry(account_id)?.set_password(secret).map_err(keyring_err)
    }

    fn delete(&self, account_id: &str) -> AppResult<()> {
        match entry(account_id)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(keyring_err(e)),
        }
    }
}
