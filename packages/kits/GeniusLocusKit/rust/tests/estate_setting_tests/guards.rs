// codechi:test rit
// Guards: the shared key-guard vector, guarded reads, and a family listing
// that drops a raw row whose key fails the guard.

use std::collections::BTreeMap;
use std::sync::Arc;

use genius_locus_kit::estate_preference_table::{EstatePreferenceTable, EstateSettingKeys};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage, TypedValue};

use super::support::{memory_table, NOW};

// ---------------------------------------------------------------------------
// Guards and failures
// ---------------------------------------------------------------------------

/// One verdict per key, shared with Swift `estateSettingKeyVector`.
const KEY_VECTOR: &[(&str, bool)] = &[
    ("consolidation", true), ("fact_confidence_floor", true), ("modes_config", true),
    ("feature_preference.fact-extraction", true), ("device_execution.phone.lattice-score", true),
    ("feature_preference.fact_judge_jev.key", true),
    ("feature_preference.", false), ("device_execution.", false), ("CONSOLIDATION", false),
    ("Feature_Preference.x", false), ("feature_preference.\u{0301}", false), ("feature_preference.\u{200D}", false),
    ("feature_preference\u{FF0E}x", false), ("consolidati\u{0435}n", false), ("consolidation\u{0}", false),
    ("consolidation ", false), ("fact_judge_jev.key", false), ("recall.effort", false), ("estate_uuid", false),
    ("lane_weights", false),
    ("feature_preference.x\u{0301}", false), ("feature_preference.\u{00E9}", false),
    ("feature_preference. x", false), ("feature_preference.a\u{200D}", false),
];

#[test]
fn the_key_guard_vector_matches_swift() {
    for (key, verdict) in KEY_VECTOR {
        assert_eq!(EstateSettingKeys::contains(key), *verdict, "{key:?}");
    }
}

#[test]
fn reads_are_guarded_as_writes_are() {
    use genius_locus_kit::estate_preference_table::{EstatePreferenceRow, FactQualityLevelSetting};
    let table = memory_table();
    table.set_jev_judge(Some("on"), Some("fixture-jev-key-NOT-REAL-7f3a9c"), false, true, NOW).unwrap();
    table.set(EstatePreferenceRow::RecallEffort, "high", NOW).unwrap();
    table.set_quality_level(FactQualityLevelSetting::KINDS[0], "95", NOW).unwrap();
    assert_eq!(table.setting("fact_judge_jev.key").unwrap(), None);
    assert_eq!(table.setting("recall.effort").unwrap(), None);
    assert_eq!(table.setting(&FactQualityLevelSetting::key(FactQualityLevelSetting::KINDS[0])).unwrap(), None);
    assert!(table.settings("fact_judge_jev.").unwrap().is_empty());
    assert!(table.settings("fact_extraction.level.").unwrap().is_empty());
    assert!(table.settings("").unwrap().is_empty());
}

#[test]
fn a_family_listing_drops_a_raw_row_whose_key_fails_the_setting_guard() {
    let storage: Arc<dyn Storage> =
        Arc::new(InMemoryStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory)));
    let table = EstatePreferenceTable::new(Arc::clone(&storage));
    table.set_setting("feature_preference.ok", "1", NOW).unwrap();
    for key in ["feature_preference. x", "feature_preference.x\u{0301}"] {
        storage.row_store().upsert(EstatePreferenceTable::TABLE_NAME, BTreeMap::from([
            ("key".to_string(), TypedValue::Text(key.into())),
            ("value".to_string(), TypedValue::Text("2".into())),
            ("updated_at".to_string(), TypedValue::Text("2026-01-01T00:00:00Z".into())),
        ]), &["key".to_string()]).unwrap();
    }
    assert_eq!(table.settings(EstateSettingKeys::FEATURE_PREFERENCE_PREFIX).unwrap(),
        BTreeMap::from([("feature_preference.ok".to_string(), "1".to_string())]));
}
