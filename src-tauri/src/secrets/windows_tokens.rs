//! CredWriteW tek kayıtta en çok 2560 bayt kabul eder. keyring, parolaları
//! UTF-16 olarak yazar. Uzun OAuth jetonlarında başı ana kayıtta, kalanı
//! aynı kasada tut. Tek örnek çalışan uygulamada yenileme ve silmeyi sırala.
use std::sync::Mutex;

use mh_core::{AppError, AppResult, ErrorCode};
use mh_sync::SecretStore;

const LIMIT: usize = 2560 / 2;
const PART: usize = 1200; // Ana kayıtta başlık için de alan bırak.
const MAX_BYTES: usize = 64 * 1024;
// RFC 6749 refresh-token içinde satır sonu yoktur. Eski kayıtlarla çakışmaz.
const PREFIX: &str = "\nMailhere:1:";

pub(super) struct WindowsTokens<S> {
    vault: S,
    lock: Mutex<()>,
}

fn incomplete() -> AppError {
    AppError::new(
        ErrorCode::Keyring,
        "Kayıtlı oturum bilgisi eksik veya bozuk. Hesabınla yeniden giriş yap.",
    )
}

struct Header<'a> {
    slot: u8,
    bytes: usize,
    first: &'a str,
}

fn parse(value: &str) -> AppResult<Option<Header<'_>>> {
    let Some(rest) = value.strip_prefix(PREFIX) else {
        return Ok(None);
    };
    let (meta, first) = rest.split_once('\n').ok_or_else(incomplete)?;
    let (slot, bytes) = meta.split_once(':').ok_or_else(incomplete)?;
    let slot = match slot {
        "0" => 0,
        "1" => 1,
        _ => return Err(incomplete()),
    };
    let bytes = bytes.parse().map_err(|_| incomplete())?;
    if !(LIMIT + 1..=MAX_BYTES).contains(&bytes) || first.len() != PART {
        return Err(incomplete());
    }
    Ok(Some(Header { slot, bytes, first }))
}

fn part_key(key: &str, slot: u8, i: usize) -> String {
    format!("{key}:part:{slot}:{i}")
}

impl<S: SecretStore> WindowsTokens<S> {
    pub(super) fn new(vault: S) -> Self {
        Self {
            vault,
            lock: Mutex::new(()),
        }
    }

    // Sondan silerek kesinti halinde de parçaların bulunabilmesini sağla.
    fn clear(&self, key: &str, slot: u8, known: usize) -> AppResult<()> {
        let mut count = known;
        for i in (known + 1)..MAX_BYTES.div_ceil(PART) {
            if self.vault.get(&part_key(key, slot, i))?.is_none() {
                break;
            }
            count = i;
        }
        for i in (1..=count).rev() {
            self.vault.delete(&part_key(key, slot, i))?;
        }
        Ok(())
    }
}

impl<S: SecretStore> SecretStore for WindowsTokens<S> {
    fn get(&self, key: &str) -> AppResult<Option<String>> {
        if !key.starts_with("oauth:") {
            return self.vault.get(key);
        }
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let Some(value) = self.vault.get(key)? else {
            return Ok(None);
        };
        let Some(h) = parse(&value)? else {
            return Ok(Some(value));
        };
        let mut token = String::with_capacity(h.bytes);
        token.push_str(h.first);
        for i in 1..h.bytes.div_ceil(PART) {
            let part = self
                .vault
                .get(&part_key(key, h.slot, i))?
                .ok_or_else(incomplete)?;
            if part.len() != PART.min(h.bytes - token.len()) {
                return Err(incomplete());
            }
            token.push_str(&part);
        }
        Ok(Some(token))
    }

    fn set(&self, key: &str, token: &str) -> AppResult<()> {
        if !key.starts_with("oauth:") {
            return self.vault.set(key, token);
        }
        // OAuth yenileme jetonu RFC 6749'a göre ASCII karakterlerinden oluşur.
        let fits = token.encode_utf16().count() <= LIMIT;
        if (!fits && !token.is_ascii()) || token.starts_with(PREFIX) || token.len() > MAX_BYTES {
            return Err(AppError::new(
                ErrorCode::Keyring,
                "Oturum bilgisi güvenli depoya uygun değil. Yeniden giriş yap.",
            ));
        }
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let old = self.vault.get(key)?;
        let previous = old.as_deref().and_then(|v| parse(v).ok().flatten());
        if fits {
            self.vault.set(key, token)?;
        } else {
            // Yeni parçalar eski jetonun üzerine yazılmaz. En son ana kayıt
            // tek CredWriteW çağrısıyla değiştirilir.
            let slot = previous.as_ref().map_or(0, |h| 1 - h.slot);
            self.clear(key, slot, 0)?;
            let write = || {
                for i in 1..token.len().div_ceil(PART) {
                    let part = &token[i * PART..token.len().min((i + 1) * PART)];
                    self.vault.set(&part_key(key, slot, i), part)?;
                }
                let root = format!("{PREFIX}{slot}:{}\n{}", token.len(), &token[..PART]);
                self.vault.set(key, &root)
            };
            if let Err(error) = write() {
                let _ = self.clear(key, slot, 0);
                return Err(error);
            }
        }
        if let Some(h) = previous {
            if self.clear(key, h.slot, h.bytes.div_ceil(PART) - 1).is_err() {
                tracing::warn!("eski oturum parçaları temizlenemedi");
            }
        }
        Ok(())
    }

    fn delete(&self, key: &str) -> AppResult<()> {
        if !key.starts_with("oauth:") {
            return self.vault.delete(key);
        }
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let old = self.vault.get(key)?;
        let header = old.as_deref().and_then(|v| parse(v).ok().flatten());
        for slot in [0, 1] {
            let known = header
                .as_ref()
                .filter(|h| h.slot == slot)
                .map_or(0, |h| h.bytes.div_ceil(PART) - 1);
            self.clear(key, slot, known)?;
        }
        self.vault.delete(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    const KEY: &str = "oauth:hesap";

    #[derive(Default)]
    struct Vault {
        data: Mutex<HashMap<String, String>>,
        fail: Mutex<Option<String>>,
    }

    impl SecretStore for Vault {
        fn get(&self, key: &str) -> AppResult<Option<String>> {
            Ok(self.data.lock().unwrap().get(key).cloned())
        }
        fn set(&self, key: &str, secret: &str) -> AppResult<()> {
            if self.fail.lock().unwrap().as_deref() == Some(key)
                || secret.encode_utf16().count() * 2 > 2560
            {
                return Err(incomplete());
            }
            self.data.lock().unwrap().insert(key.into(), secret.into());
            Ok(())
        }
        fn delete(&self, key: &str) -> AppResult<()> {
            self.data.lock().unwrap().remove(key);
            Ok(())
        }
    }

    #[test]
    fn eski_kayit_sinir_yenileme_ve_silme() {
        let store = WindowsTokens::new(Vault::default());
        store.vault.set(KEY, "eski").unwrap();
        assert_eq!(store.get(KEY).unwrap().as_deref(), Some("eski"));
        assert!(store.vault.set(KEY, &"x".repeat(1281)).is_err());
        for n in [1280, 1281, 2400, 2401, 5300, MAX_BYTES, 1500, 100] {
            let token: String = (0..n).map(|i| (b'A' + (i % 23) as u8) as char).collect();
            store.set(KEY, &token).unwrap();
            assert_eq!(store.get(KEY).unwrap(), Some(token));
            assert_eq!(
                store.vault.data.lock().unwrap().len(),
                if n <= LIMIT { 1 } else { n.div_ceil(PART) }
            );
        }
        store.set(KEY, &"t".repeat(4200)).unwrap();
        store.delete(KEY).unwrap();
        store.delete(KEY).unwrap();
        assert!(store.vault.data.lock().unwrap().is_empty());
    }

    #[test]
    fn yarim_yazmada_eski_jeton_korunur() {
        let store = WindowsTokens::new(Vault::default());
        let old = "o".repeat(2100);
        store.set(KEY, &old).unwrap();
        for bad in [part_key(KEY, 1, 2), KEY.to_owned()] {
            *store.vault.fail.lock().unwrap() = Some(bad);
            assert!(store.set(KEY, &"z".repeat(4096)).is_err());
            assert_eq!(store.get(KEY).unwrap().as_ref(), Some(&old));
            assert_eq!(store.vault.data.lock().unwrap().len(), 2);
        }
        assert!(store.set(KEY, &"z".repeat(MAX_BYTES + 1)).is_err());
        assert_eq!(store.get(KEY).unwrap(), Some(old));
    }

    #[test]
    fn eksik_ve_bozuk_kayit_kullanilmaz() {
        let store = WindowsTokens::new(Vault::default());
        store.set(KEY, &"a".repeat(5000)).unwrap();
        store.vault.delete(&part_key(KEY, 0, 1)).unwrap();
        assert!(store.get(KEY).is_err());
        store.delete(KEY).unwrap();
        assert!(store.vault.data.lock().unwrap().is_empty());
        store
            .vault
            .set(KEY, &format!("{PREFIX}1:999999999\nx"))
            .unwrap();
        assert!(store.get(KEY).is_err());
        store.set(KEY, "yeni").unwrap();
        assert_eq!(store.get(KEY).unwrap().as_deref(), Some("yeni"));
    }

    #[test]
    fn diger_hesaplar_ve_parolalar_ayri_kalir() {
        let store = WindowsTokens::new(Vault::default());
        let other = "oauth:diger";
        for name in ["db-key", "db-key-kilitli", "hesap"] {
            store.set(name, PREFIX).unwrap();
            assert_eq!(store.get(name).unwrap().as_deref(), Some(PREFIX));
            store.delete(name).unwrap();
        }
        store.set(KEY, &"x".repeat(4000)).unwrap();
        store.set(other, &"b".repeat(4000)).unwrap();
        store.delete(KEY).unwrap();
        assert_eq!(store.get(other).unwrap(), Some("b".repeat(4000)));
    }

    #[cfg(windows)]
    #[test]
    fn windows_gercek_kasada_uzun_jeton() {
        let key = format!(
            "oauth:test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let store = super::super::keyring_store();
        let token = "simulated-".repeat(500);
        assert!(matches!(
            super::super::entry(&key).unwrap().set_password(&token),
            Err(keyring::Error::TooLong(_, 2560))
        ));
        store.set(&key, &token).unwrap();
        let loaded = super::super::keyring_store().get(&key).unwrap();
        let rotated = "new-".repeat(480);
        store.set(&key, &rotated).unwrap();
        let renewed = super::super::keyring_store().get(&key).unwrap();
        store.delete(&key).unwrap();
        assert_eq!(loaded, Some(token));
        assert_eq!(renewed, Some(rotated));
        assert_eq!(store.get(&key).unwrap(), None);
        for slot in [0, 1] {
            for i in 1..=4 {
                assert!(super::super::Native
                    .get(&part_key(&key, slot, i))
                    .unwrap()
                    .is_none());
            }
        }
    }
}
