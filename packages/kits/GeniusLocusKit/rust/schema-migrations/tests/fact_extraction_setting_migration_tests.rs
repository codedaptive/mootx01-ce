// codechi:test rit
//! Gate tests for the GLK 1.7 → 1.8 fact-extraction-setting migration capsule.
//! Rust twin of Swift `FactExtractionSettingMigrationTests.swift`.
//!
//! Six gate tests (G1–G6): enum default, absent-means-off seeding,
//! stored-value preservation, stamp advance to V1_8, idempotent re-run,
//! and unrecognised-value fallback.

use std::sync::Arc;

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::estate_preference::{EstatePreferenceKey, EstatePreferenceValue};
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit_migrations::FactExtractionSettingMigrationExt;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::Storage;

const NOW: i64 = 1_790_000_000_000; // millis — 2026-09-22

fn make_estate() -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>) {
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("InMemoryDrawerStore::new"));
    let storage: Arc<dyn Storage> = store
        .storage()
        .expect("InMemoryDrawerStore exposes storage");
    // Stamp V1_7 so the chain considers the estate historical and below current.
    EstateFormatStore::new(Arc::clone(&storage))
        .stamp(EstateFormatVersion::V1_7, NOW)
        .expect("stamp V1_7");
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(
            Arc::clone(&store) as Arc<dyn DrawerStore>,
            OwnerCredentials::new("mig18-test-owner"),
            0,
            100,
        )
        .expect("EstateCoordinator::open");
    (coord, handle, storage)
}

// ---------------------------------------------------------------------------
// G1 EstatePreferenceValue default
// ---------------------------------------------------------------------------

#[test]
fn g1_estate_preference_value_default_is_on() {
    let def = EstatePreferenceValue::default();
    assert_eq!(def, EstatePreferenceValue::On);
    assert_eq!(def.as_str(), "on");
    // Roundtrip: from_str returns Some for known values, None for garbage.
    assert_eq!(EstatePreferenceValue::from_str("on"), Some(EstatePreferenceValue::On));
    assert_eq!(EstatePreferenceValue::from_str("off"), Some(EstatePreferenceValue::Off));
    assert_eq!(EstatePreferenceValue::from_str("garbage"), None);
    // The fact-extraction setting is the preferences-table row "fact_extraction".
    assert_eq!(EstatePreferenceKey::FactExtraction.as_str(), "fact_extraction");
    assert_eq!(EstatePreferenceKey::from_str("fact_extraction"), Some(EstatePreferenceKey::FactExtraction));
}

// ---------------------------------------------------------------------------
// G2 absent-means-off seeding
// ---------------------------------------------------------------------------

#[test]
fn g2_migration_seeds_fact_extraction_off_when_absent() {
    let (coord, handle, storage) = make_estate();

    // Key must be absent before the capsule runs.
    let raw_before = coord
        .preference_table(&handle)
        .ok()
        .and_then(|t| t.setting(EstatePreferenceKey::FactExtraction.as_str()).ok())
        .flatten();
    assert!(raw_before.is_none(), "key must be absent before migration");

    // Run the capsule.
    coord
        .run_fact_extraction_setting_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("capsule succeeded");

    // The key must now be physically present with value "off".
    let raw_after = coord
        .preference_table(&handle)
        .ok()
        .and_then(|t| t.setting(EstatePreferenceKey::FactExtraction.as_str()).ok())
        .flatten();
    assert_eq!(raw_after.as_deref(), Some("off"), "migration seeded fact_extraction = off");

    let after = coord
        .provisioned_preference(&handle, EstatePreferenceKey::FactExtraction)
        .expect("provisioned_preference after migration");
    assert_eq!(after, EstatePreferenceValue::Off);
    drop(storage);
}

// ---------------------------------------------------------------------------
// G3 stored value preserved
// ---------------------------------------------------------------------------

#[test]
fn g3b_manifest_held_value_is_not_seeded_over_so_the_fold_carries_it() {
    let (coord, handle, storage) = make_estate();
    coord
        .estate_for(&handle)
        .expect("estate open")
        .set_meta(EstatePreferenceKey::FactExtraction.as_str(), "off")
        .expect("manifest write");

    coord.run_fact_extraction_setting_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).expect("capsule succeeded");

    let table = coord.preference_table(&handle).expect("preference table");
    assert_eq!(table.setting(EstatePreferenceKey::FactExtraction.as_str()).unwrap(), None, "no seed over a manifest-held value");
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::CURRENT, NOW).unwrap();
    let folded = genius_locus_kit_migrations::manifest_preference_fold::run(storage.as_ref(), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &table, NOW).expect("fold");
    assert_eq!(folded.copied, vec![EstatePreferenceKey::FactExtraction.as_str().to_string()]);
    assert_eq!(
        coord.provisioned_preference(&handle, EstatePreferenceKey::FactExtraction).unwrap(),
        EstatePreferenceValue::Off
    );
}

#[test]
fn g3c_an_unreadable_table_row_is_held_not_seeded_over() {
    use genius_locus_kit::estate_preference_table::EstatePreferenceTable;
    use persistence_kit::{Column, StoragePredicate, TypedValue};
    let (coord, handle, storage) = make_estate();
    coord.preference_table(&handle).expect("table").ensure().expect("ensure");
    storage.row_store().upsert(EstatePreferenceTable::TABLE_NAME, std::collections::BTreeMap::from([
        ("key".to_string(), TypedValue::Text(EstatePreferenceKey::FactExtraction.as_str().into())),
        ("value".to_string(), TypedValue::Blob(vec![1, 2])),
        ("updated_at".to_string(), TypedValue::Text("2026-01-01T00:00:00Z".into())),
    ]), &["key".to_string()]).expect("upsert");

    coord.run_fact_extraction_setting_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).expect("capsule succeeded");

    let predicate = StoragePredicate::Eq(Column::new(EstatePreferenceTable::TABLE_NAME, "key"),
        TypedValue::Text(EstatePreferenceKey::FactExtraction.as_str().into()));
    let rows = storage.row_store().query(EstatePreferenceTable::TABLE_NAME, Some(&predicate), &[], None, None).expect("query");
    assert_eq!(rows.first().and_then(|row| row.get("value")), Some(&TypedValue::Blob(vec![1, 2])), "the capsule does not seed over it");
}

fn migration_preserves_stored(value: EstatePreferenceValue, raw_value: &str) {
    let (coord, handle, storage) = make_estate();

    coord
        .provision_preference(&handle, EstatePreferenceKey::FactExtraction, value, 0)
        .expect("provision preference");

    // Run the capsule.
    coord
        .run_fact_extraction_setting_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("capsule succeeded");

    // The capsule must not overwrite an existing value.
    let after = coord
        .provisioned_preference(&handle, EstatePreferenceKey::FactExtraction)
        .expect("provisioned after migration");
    assert_eq!(after, value, "capsule must not overwrite the stored value");

    let raw = coord
        .preference_table(&handle)
        .ok()
        .and_then(|t| t.setting(EstatePreferenceKey::FactExtraction.as_str()).ok())
        .flatten();
    assert_eq!(raw.as_deref(), Some(raw_value));
    // The stamp advances to V1_8 even when the value was pre-set.
    let stamp = EstateFormatStore::new(Arc::clone(&storage))
        .read_if_present()
        .expect("read_if_present");
    assert_eq!(stamp, Some(EstateFormatVersion::V1_8), "capsule stamps V1_8 even when value is pre-set");

}

macro_rules! stored_value_case {
    ($name:ident, $value:expr, $raw:literal) => {
        #[test]
        fn $name() { migration_preserves_stored($value, $raw); }
    };
}
stored_value_case!(g3_migration_preserves_stored_off, EstatePreferenceValue::Off, "off");
stored_value_case!(g3_migration_preserves_stored_on, EstatePreferenceValue::On, "on");

// ---------------------------------------------------------------------------
// G4 stamp advance to V1_8
// ---------------------------------------------------------------------------

#[test]
fn g4_migration_stamps_v1_8() {
    let (coord, handle, storage) = make_estate();

    coord
        .run_fact_extraction_setting_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("capsule succeeded");

    let stamp = EstateFormatStore::new(Arc::clone(&storage))
        .read_if_present()
        .expect("read_if_present");
    assert_eq!(stamp, Some(EstateFormatVersion::V1_8), "capsule must stamp V1_8");
    // The capsule stamps V1_8 in isolation; later capsules carry the estate
    // on to `EstateFormatVersion::CURRENT`, which sits at or above V1_8.
    assert!(EstateFormatVersion::V1_8 <= EstateFormatVersion::CURRENT);
}

// ---------------------------------------------------------------------------
// G5 idempotent re-run
// ---------------------------------------------------------------------------

#[test]
fn g5_migration_is_idempotent() {
    let (coord, handle, storage) = make_estate();

    // First run: seeds and stamps.
    coord
        .run_fact_extraction_setting_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("first run succeeded");
    // Second run: must not fail and must leave the value unchanged.
    coord
        .run_fact_extraction_setting_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("second run succeeded");

    let after = coord
        .provisioned_preference(&handle, EstatePreferenceKey::FactExtraction)
        .expect("provisioned after second run");
    assert_eq!(after, EstatePreferenceValue::Off, "second run must leave value at Off");

    let stamp = EstateFormatStore::new(Arc::clone(&storage))
        .read_if_present()
        .expect("read_if_present");
    assert_eq!(stamp, Some(EstateFormatVersion::V1_8), "second run must leave stamp at V1_8");
}

// ---------------------------------------------------------------------------
// G6 accessor unrecognised-value fallback
// ---------------------------------------------------------------------------

#[test]
fn g6_provisioned_preference_returns_off_for_unrecognised_value_garbage() {
    let (coord, handle, _storage) = make_estate();

    // Write an unrecognised value directly into the setting row.
    coord
        .preference_table(&handle)
        .expect("estate open")
        .set_setting(EstatePreferenceKey::FactExtraction.as_str(), "garbage", 0)
        .expect("set_setting succeeded");

    // The accessor uses the key's default for an unrecognised value.
    let result = coord
        .provisioned_preference(&handle, EstatePreferenceKey::FactExtraction)
        .expect("provisioned_preference");
    assert_eq!(result, EstatePreferenceValue::Off, "unrecognised value must fall back to Off");
}
