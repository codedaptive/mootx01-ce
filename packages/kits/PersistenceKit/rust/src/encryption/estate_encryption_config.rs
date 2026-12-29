//! `EstateEncryptionConfig`: the per-estate encryption configuration, its redacting Debug and its key accessors.

use aes_gcm::{
    aead::{KeyInit, OsRng},
    Aes256Gcm,
};

use super::raw_key_hex_literal::raw_key_refused;
use super::{EncryptionMode, RAW_KEY_BYTE_COUNT};
use crate::StorageResult;

#[derive(Clone)]
pub struct EstateEncryptionConfig {
    /// The at-rest encryption mode.
    pub mode: EncryptionMode,
    pub key_identifier: Option<String>,
    pub(crate) key: Option<Vec<u8>>,
}

/// Manually implemented Debug that redacts the `key` field.
///
/// The raw key bytes must never appear in logs, debug output, or panic
/// messages. `key_identifier` is shown (it is public and non-secret — it
/// is the row's key ID column, written to disk). `key` is replaced by
/// `"<REDACTED>"` regardless of whether it is `Some` or `None`.
impl std::fmt::Debug for EstateEncryptionConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EstateEncryptionConfig")
            .field("mode", &self.mode)
            .field("key_identifier", &self.key_identifier)
            .field("key", &"<REDACTED>")
            .finish()
    }
}

impl EstateEncryptionConfig {
    /// Plaintext mode — no key minted. The default for all estates.
    pub fn plaintext() -> Self {
        EstateEncryptionConfig {
            mode: EncryptionMode::Plaintext,
            key_identifier: None,
            key: None,
        }
    }

    /// Row-encryption mode — generates a fresh full-entropy 256-bit key
    /// and a UUID key identifier (the FileVault / crypto-wallet model:
    /// the key is generated for the user, never chosen as a passphrase).
    pub fn row_encryption() -> Self {
        let key = Aes256Gcm::generate_key(OsRng);
        EstateEncryptionConfig {
            mode: EncryptionMode::RowEncryption,
            key_identifier: Some(uuid::Uuid::new_v4().to_string()),
            key: Some(key.to_vec()),
        }
    }

    /// Full-database mode — mints a fresh full-entropy 256-bit key used as the
    /// SQLCipher whole-file key (supplied via `PRAGMA key` at open). The key
    /// identifier records provenance; the per-row content seam is bypassed for
    /// this mode because the whole file, schema included, is encrypted.
    pub fn full_database() -> Self {
        let key = Aes256Gcm::generate_key(OsRng);
        EstateEncryptionConfig {
            mode: EncryptionMode::FullDatabase,
            key_identifier: Some(uuid::Uuid::new_v4().to_string()),
            key: Some(key.to_vec()),
        }
    }

    /// Full-database mode under a caller-supplied key — the per-install key
    /// loaded from the shared `db.key`, so every handle on the same estates
    /// directory (across both resident services) opens the file with the same
    /// SQLCipher key. The key identifier is a fixed, non-secret marker (the
    /// whole-file mode writes no per-row keyID, so it is provenance only).
    pub fn full_database_with_key(key: Vec<u8>) -> Self {
        EstateEncryptionConfig {
            mode: EncryptionMode::FullDatabase,
            key_identifier: Some("install-whole-file".to_string()),
            key: Some(key),
        }
    }

    /// True only for the per-row encrypting mode (Mode 2 / RowEncryption).
    ///
    /// Plaintext (Mode 1) carries no crypto. FullDatabase (Mode 3) protects the
    /// whole file via SQLCipher at the connection layer, so the per-row
    /// content/keyID seam is a no-op for it. Centralising the test here keeps
    /// the three seam call sites (`encrypted_for_write`, `decrypted_for_read`,
    /// `assert_content_key_id_invariant`) consistent, and `SqliteStorage::new`
    /// leaves the file-decided keying out for this mode.
    pub(crate) fn uses_row_crypto(&self) -> bool {
        matches!(self.mode, EncryptionMode::RowEncryption)
    }

    /// The raw whole-file key, for FullDatabase estates only; `None` for every
    /// other mode. `SqliteStorage::new` hands it to `decide_file_key` as the
    /// configured key. Never logged.
    pub(crate) fn full_database_key(&self) -> Option<&[u8]> {
        if self.mode != EncryptionMode::FullDatabase {
            return None;
        }
        self.key.as_deref()
    }

    /// The whole-file SQLCipher key as a lowercase hex string, for FullDatabase
    /// estates only. `None` for every other mode (no whole-file key is set, so
    /// the database is a normal unencrypted SQLite file). The hex is consumed by
    /// the SQLite backend as `PRAGMA key = "x'<hex>'"`, which uses the bytes as
    /// the raw 256-bit cipher key (no passphrase KDF — the key is already
    /// full-entropy). Never logged; the raw key stays redacted in Debug.
    ///
    /// A FullDatabase key that is not `RAW_KEY_BYTE_COUNT` bytes is
    /// `InvalidConfiguration` (`RAW_KEY_REFUSAL`), so a key of the wrong length
    /// is refused where the estate or shard is opened. A zero-byte key in
    /// particular never becomes an empty hex, which every SQL site reads as
    /// "no key" and would open plaintext.
    pub(crate) fn full_database_key_hex(&self) -> StorageResult<Option<String>> {
        if self.mode != EncryptionMode::FullDatabase {
            return Ok(None);
        }
        match self.key.as_deref() {
            None => Ok(None),
            Some(k) if k.len() == RAW_KEY_BYTE_COUNT => Ok(Some(estate_encryption::key_hex(k))),
            Some(_) => Err(raw_key_refused()),
        }
    }
}
