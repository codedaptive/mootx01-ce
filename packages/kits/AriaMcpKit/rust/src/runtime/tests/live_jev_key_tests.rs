// codechi:test rit
use crate::runtime::*;

/// The live key source follows the table: a key appears once the switch is
/// on and a key set, and is gone as soon as the switch is off or the key
/// cleared, without a new extractor.
#[test]
fn the_live_jev_key_follows_the_table_at_each_read() {
    use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage, TypedValue};
    let storage: std::sync::Arc<dyn Storage> = std::sync::Arc::new(persistence_kit::inmemory::InMemoryStorage::new(
        EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory)));
    let table = genius_locus_kit::estate_preference_table::EstatePreferenceTable::new(std::sync::Arc::clone(&storage));
    let source = live_jev_key(table.clone());
    assert!(source().is_none(), "off by default");
    table.set_jev_judge(Some("on"), Some("fixture-jev-key-NOT-REAL-7f3a9c"), false, true, 0).unwrap();
    assert_eq!(source().map(|key| key.value().to_string()).as_deref(), Some("fixture-jev-key-NOT-REAL-7f3a9c"));
    table.set_jev_judge(Some("off"), None, false, false, 0).unwrap();
    assert!(source().is_none(), "the switch off stops it");
    table.set_jev_judge(Some("on"), None, true, false, 0).unwrap();
    assert!(source().is_none(), "a cleared key stops it");
    // A switch row that names nothing, written straight to the row store: no
    // setter writes a value outside on and off.
    storage.row_store().upsert(genius_locus_kit::estate_preference_table::EstatePreferenceTable::TABLE_NAME,
        std::collections::BTreeMap::from([
            ("key".to_string(), TypedValue::Text("fact_judge_jev.switch".into())),
            ("value".to_string(), TypedValue::Text("maybe".into())),
            ("updated_at".to_string(), TypedValue::Text("1970-01-01T00:00:00Z".into())),
        ]), &["key".to_string()]).unwrap();
    assert!(source().is_none(), "a switch that names nothing keeps it off");
}
