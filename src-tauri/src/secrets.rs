//! Secrets (OAuth tokens, private keys) live only in the OS credential store:
//! Windows Credential Manager, macOS Keychain or Linux Secret Service.
//! They are never written to settings files, logs or Git, and are never sent
//! back to the UI. The UI can only ask whether a secret exists.

use std::collections::HashMap;
use std::sync::Mutex;

/// Credential Manager "service" name; entries appear as e.g. `spotify:refresh_token`.
const SERVICE: &str = "com.resonance.player";

#[derive(Debug, thiserror::Error)]
pub enum SecretError {
    #[error("credential store unavailable: {0}")]
    Store(String),
}

pub trait SecretStore: Send + Sync {
    fn set(&self, source: &str, key: &str, value: &str) -> Result<(), SecretError>;
    fn get(&self, source: &str, key: &str) -> Result<Option<String>, SecretError>;
    fn delete(&self, source: &str, key: &str) -> Result<(), SecretError>;

    fn exists(&self, source: &str, key: &str) -> bool {
        matches!(self.get(source, key), Ok(Some(_)))
    }

    /// Remove every listed key for a source (used by "Disconnect").
    fn delete_all(&self, source: &str, keys: &[&str]) -> Result<(), SecretError> {
        keys.iter().try_for_each(|k| self.delete(source, k))
    }
}

fn account(source: &str, key: &str) -> String {
    format!("{source}:{key}")
}

/// The real OS credential store.
pub struct KeyringStore;

impl SecretStore for KeyringStore {
    fn set(&self, source: &str, key: &str, value: &str) -> Result<(), SecretError> {
        let e =
            keyring::v1::Entry::new(SERVICE, &account(source, key)).map_err(|e| SecretError::Store(e.to_string()))?;
        e.set_password(value).map_err(|e| SecretError::Store(e.to_string()))
    }

    fn get(&self, source: &str, key: &str) -> Result<Option<String>, SecretError> {
        let e =
            keyring::v1::Entry::new(SERVICE, &account(source, key)).map_err(|e| SecretError::Store(e.to_string()))?;
        match e.get_password() {
            Ok(v) => Ok(Some(v)),
            Err(keyring::v1::Error::NoEntry) => Ok(None),
            Err(e) => Err(SecretError::Store(e.to_string())),
        }
    }

    fn delete(&self, source: &str, key: &str) -> Result<(), SecretError> {
        let e =
            keyring::v1::Entry::new(SERVICE, &account(source, key)).map_err(|e| SecretError::Store(e.to_string()))?;
        match e.delete_credential() {
            Ok(()) | Err(keyring::v1::Error::NoEntry) => Ok(()),
            Err(e) => Err(SecretError::Store(e.to_string())),
        }
    }
}

/// In-memory store for tests.
#[derive(Default)]
pub struct MemoryStore(Mutex<HashMap<String, String>>);

impl SecretStore for MemoryStore {
    fn set(&self, source: &str, key: &str, value: &str) -> Result<(), SecretError> {
        self.0.lock().unwrap().insert(account(source, key), value.to_string());
        Ok(())
    }
    fn get(&self, source: &str, key: &str) -> Result<Option<String>, SecretError> {
        Ok(self.0.lock().unwrap().get(&account(source, key)).cloned())
    }
    fn delete(&self, source: &str, key: &str) -> Result<(), SecretError> {
        self.0.lock().unwrap().remove(&account(source, key));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_store_semantics() {
        let s = MemoryStore::default();
        assert_eq!(s.get("spotify", "token").unwrap(), None);
        s.set("spotify", "token", "abc").unwrap();
        assert!(s.exists("spotify", "token"));
        assert!(!s.exists("apple", "token"), "sources are separate");
        s.delete_all("spotify", &["token", "missing"]).unwrap();
        assert!(!s.exists("spotify", "token"));
    }

    /// Touches the real Windows Credential Manager (creates and removes one test entry).
    /// Run explicitly: `cargo test --lib keyring_round_trip -- --ignored`
    #[test]
    #[ignore = "uses the real OS credential store"]
    fn keyring_round_trip() {
        let s = KeyringStore;
        let (src, key) = ("selftest", "round_trip");
        s.set(src, key, "s3cr3t-✓").unwrap();
        assert_eq!(s.get(src, key).unwrap().as_deref(), Some("s3cr3t-✓"));
        s.delete(src, key).unwrap();
        assert_eq!(s.get(src, key).unwrap(), None);
        s.delete(src, key).unwrap(); // deleting twice is fine
    }
}
