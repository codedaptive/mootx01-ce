// codechi:test rit
// Protection: encrypted estates never store the plain value at rest, a
// plaintext estate does, and an encrypted file opened without its key refuses.

use std::sync::Arc;

use genius_locus_kit::estate_preference_table::{EstatePreferenceRow, EstatePreferenceTable};
use persistence_kit::{EstateEncryptionConfig, Storage};

use super::support::{fresh_path, sqlite_at, CANNED_KEY, NOW};

/// Every byte of the database file and its WAL/SHM/journal siblings.
fn stored_bytes(path: &std::path::Path) -> Vec<u8> {
    let mut all = Vec::new();
    for suffix in ["", "-wal", "-shm", "-journal"] {
        if let Ok(bytes) = std::fs::read(format!("{}{suffix}", path.display())) {
            all.extend(bytes);
        }
    }
    all
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|window| window == needle)
}

#[test]
fn full_database_and_row_encryption_never_store_the_plain_value_and_plaintext_does() {
    for (encryption, sealed, label) in [
        (EstateEncryptionConfig::full_database(), true, "full database"),
        (EstateEncryptionConfig::row_encryption(), true, "row encryption"),
        (EstateEncryptionConfig::plaintext(), false, "plaintext"),
    ] {
        let (_dir, path) = fresh_path();
        {
            let storage: Arc<dyn Storage> = Arc::new(sqlite_at(&path, encryption).expect("open sqlite"));
            let table = EstatePreferenceTable::new(Arc::clone(&storage));
            table.set_jev_judge(None, Some(CANNED_KEY), false, !sealed, NOW).unwrap();
            assert_eq!(table.value(EstatePreferenceRow::JevJudgeKey).unwrap().as_deref(), Some(CANNED_KEY), "{label}");
        }
        let holds_plain = contains(&stored_bytes(&path), CANNED_KEY.as_bytes());
        assert_eq!(holds_plain, !sealed, "{label}: plain value at rest = {holds_plain}");
    }
}

#[test]
fn an_encrypted_estate_opened_without_its_key_refuses_and_is_never_read_or_written_plaintext() {
    let (_dir, path) = fresh_path();
    {
        let storage: Arc<dyn Storage> =
            Arc::new(sqlite_at(&path, EstateEncryptionConfig::full_database()).expect("open sqlite"));
        EstatePreferenceTable::new(storage).set_jev_judge(None, Some(CANNED_KEY), false, false, NOW).unwrap();
    }
    let before = std::fs::read(&path).unwrap();
    let refused = match sqlite_at(&path, EstateEncryptionConfig::plaintext()) {
        Err(_) => true,
        Ok(storage) => {
            let table = EstatePreferenceTable::new(Arc::new(storage));
            table.values().is_err() || table.set(EstatePreferenceRow::RecallEffort, "high", NOW).is_err()
        }
    };
    assert!(refused);
    assert!(!contains(&stored_bytes(&path), CANNED_KEY.as_bytes()));
    assert_eq!(std::fs::read(&path).unwrap(), before, "the encrypted file is left as it was");
}
