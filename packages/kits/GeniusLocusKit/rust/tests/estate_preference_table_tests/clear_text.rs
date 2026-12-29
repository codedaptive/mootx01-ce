// codechi:test rit
// Clear text: a key on a plaintext estate needs the opt-in; an encrypted
// estate needs none.

use std::sync::Arc;

use genius_locus_kit::estate_preference_table::{EstatePreferenceRow, EstatePreferenceTable};
use persistence_kit::{EstateEncryptionConfig, Storage};

use super::support::{audit_events, fresh_path, memory_table, sqlite_at, CANNED_KEY, NOW};

/// Swift twin: `EstatePreferenceTableTests.plaintextKeyNeedsOptIn`.
#[test]
fn a_key_on_a_plaintext_estate_is_refused_without_the_opt_in_and_stored_with_it() {
    use genius_locus_kit::estate_preference_table::JevJudgeSettingError;
    assert!(memory_table().0.stores_in_clear());
    for (encryption, in_clear, label) in [
        (EstateEncryptionConfig::plaintext(), true, "plaintext"),
        (EstateEncryptionConfig::off(), true, "off"),
        (EstateEncryptionConfig::row_encryption(), false, "row encryption"),
        (EstateEncryptionConfig::full_database(), false, "full database"),
    ] {
        let (_dir, path) = fresh_path();
        {
            let storage: Arc<dyn Storage> = Arc::new(sqlite_at(&path, encryption).expect("open sqlite"));
            let table = EstatePreferenceTable::new(Arc::clone(&storage));
            // A real estate carries PersistenceKit's migrations ledger; a bare
            // fixture file gets it from `ensure()`.
            table.ensure().unwrap();
            assert_eq!(table.stores_in_clear(), in_clear, "{label}");
            if in_clear {
                let refused = table.set_jev_judge(Some("on"), Some(CANNED_KEY), false, false, NOW).unwrap_err();
                assert_eq!(refused, JevJudgeSettingError::PlaintextKeyRefused);
                assert!(refused.to_string().contains("--allow-plaintext-key"));
                assert!(!refused.to_string().contains(CANNED_KEY));
                // Nothing written, the switch included, and nothing audited.
                assert!(table.values().unwrap().is_empty());
                assert!(audit_events(&storage).is_empty());
            }
            table.set_jev_judge(Some("on"), Some(CANNED_KEY), false, in_clear, NOW).unwrap();
            assert_eq!(table.value(EstatePreferenceRow::JevJudgeKey).unwrap().as_deref(), Some(CANNED_KEY), "{label}");
            // The switch and a clear never need the opt-in.
            table.set_jev_judge(Some("off"), None, true, false, NOW).unwrap();
            assert_eq!(table.value(EstatePreferenceRow::JevJudgeKey).unwrap(), None);
        }
    }
}
