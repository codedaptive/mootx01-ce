// codechi:test rit
//! Gate tests for the GLK 1.8 → 1.9 preference-seed migration capsule.
//! Rust twin of Swift `PreferenceSeedMigrationTests.swift`.
//!
//! Two gates: a 1.8 estate gains the five seeded preference keys
//! and is stamped V1_9; an existing "off" survives,
//! whether the preferences table holds it or an older build left it in the
//! manifest for the upgrade's fold.

use std::sync::Arc;

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::estate_preference::{EstatePreferenceKey, EstatePreferenceValue};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit_migrations::{preference_seed_keys, PreferenceSeedMigrationExt};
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
    // Stamp V1_8 so the chain considers the estate historical and below current.
    EstateFormatStore::new(Arc::clone(&storage))
        .stamp(EstateFormatVersion::V1_8, NOW)
        .expect("stamp V1_8");
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(
            Arc::clone(&store) as Arc<dyn DrawerStore>,
            OwnerCredentials::new("mig19-test-owner"),
            0,
            100,
        )
        .expect("EstateCoordinator::open");
    (coord, handle, storage)
}

// ---------------------------------------------------------------------------
// G1 a 1.8 estate gains five keys and the V1_9 stamp
// ---------------------------------------------------------------------------

#[test]
fn g1_migration_seeds_five_preferences_and_stamps_v1_9() {
    let (coord, handle, storage) = make_estate();

    let keys = preference_seed_keys();
    assert_eq!(keys.len(), 5);
    assert!(!keys.contains(&EstatePreferenceKey::FactExtraction));
    assert!(!keys.contains(&EstatePreferenceKey::FactExtractor),
        "fact_extractor is not seeded; absent reads as Nuextract by default");
    for key in &keys {
        let raw_before = coord
            .preference_table(&handle)
            .expect("estate open")
            .setting(key.as_str())
            .expect("setting read");
        assert!(raw_before.is_none(), "{} must be absent before migration", key.as_str());
    }

    coord
        .run_preference_seed_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("capsule succeeded");

    for key in &keys {
        let raw_after = coord
            .preference_table(&handle)
            .expect("estate open")
            .setting(key.as_str())
            .expect("setting read");
        assert_eq!(raw_after.as_deref(), Some("on"), "migration seeded {} = on", key.as_str());
        let after = coord
            .provisioned_preference(&handle, *key)
            .expect("provisioned_preference after migration");
        assert_eq!(after, EstatePreferenceValue::On);
    }
    assert_eq!(
        storage.current_schema_version_for("GLKRecallRatings").expect("ledger read"),
        1,
        "recall_ratings ladder must record version 1"
    );
    assert_eq!(
        storage.row_store().count("recall_ratings", None).expect("count"),
        0,
        "recall_ratings is empty"
    );
    let stamp = EstateFormatStore::new(Arc::clone(&storage))
        .read_if_present()
        .expect("read_if_present");
    assert_eq!(stamp, Some(EstateFormatVersion::V1_9), "capsule must stamp V1_9");
    assert_eq!(EstateFormatVersion::CURRENT, EstateFormatVersion::V1_19);
}

// ---------------------------------------------------------------------------
// G2b a manifest value an older build left is not seeded over
// ---------------------------------------------------------------------------

#[test]
fn g2b_manifest_held_value_is_not_seeded_over_so_the_fold_carries_it() {
    let (coord, handle, storage) = make_estate();
    coord
        .estate_for(&handle)
        .expect("estate open")
        .set_meta(EstatePreferenceKey::Consolidation.as_str(), "off")
        .expect("manifest write");

    coord.run_preference_seed_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).expect("capsule succeeded");

    let table = coord.preference_table(&handle).expect("preference table");
    assert_eq!(table.setting(EstatePreferenceKey::Consolidation.as_str()).unwrap(), None, "no seed over a manifest-held value");
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::CURRENT, NOW).unwrap();
    let folded = genius_locus_kit_migrations::manifest_preference_fold::run(storage.as_ref(), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &table, NOW).expect("fold");
    assert_eq!(folded.copied, vec![EstatePreferenceKey::Consolidation.as_str().to_string()]);
    assert_eq!(
        coord.provisioned_preference(&handle, EstatePreferenceKey::Consolidation).unwrap(),
        EstatePreferenceValue::Off
    );
}

// ---------------------------------------------------------------------------
// G2c a table row whose value does not read is held
// ---------------------------------------------------------------------------

#[test]
fn g2c_a_table_row_whose_value_does_not_read_is_held_not_seeded_over() {
    use persistence_kit::{Column, StoragePredicate, TypedValue};
    use genius_locus_kit::estate_preference_table::EstatePreferenceTable;
    let (coord, handle, storage) = make_estate();
    coord.preference_table(&handle).expect("table").ensure().expect("ensure");
    storage.row_store().upsert(EstatePreferenceTable::TABLE_NAME, std::collections::BTreeMap::from([
        ("key".to_string(), TypedValue::Text(EstatePreferenceKey::Consolidation.as_str().into())),
        ("value".to_string(), TypedValue::Blob(vec![1, 2])),
        ("updated_at".to_string(), TypedValue::Text("2026-01-01T00:00:00Z".into())),
    ]), &["key".to_string()]).expect("upsert");

    coord.run_preference_seed_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).expect("capsule succeeded");

    let predicate = StoragePredicate::Eq(Column::new(EstatePreferenceTable::TABLE_NAME, "key"),
        TypedValue::Text(EstatePreferenceKey::Consolidation.as_str().into()));
    let rows = storage.row_store().query(EstatePreferenceTable::TABLE_NAME, Some(&predicate), &[], None, None).expect("query");
    assert_eq!(rows.first().and_then(|row| row.get("value")), Some(&TypedValue::Blob(vec![1, 2])), "the capsule does not seed over it");
}

// ---------------------------------------------------------------------------
// G2 an existing "off" survives
// ---------------------------------------------------------------------------

#[test]
fn g2_migration_preserves_explicit_off() {
    let (coord, handle, storage) = make_estate();

    // Pre-write Off for one seeded key through the public provisioner.
    coord
        .provision_preference(&handle, EstatePreferenceKey::Maintenance, EstatePreferenceValue::Off, 0)
        .expect("provision Off");

    coord
        .run_preference_seed_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("capsule succeeded");

    // The pre-set key keeps Off; the other four are seeded On.
    let after = coord
        .provisioned_preference(&handle, EstatePreferenceKey::Maintenance)
        .expect("provisioned after migration");
    assert_eq!(after, EstatePreferenceValue::Off, "capsule must not overwrite Off");
    let raw = coord
        .preference_table(&handle)
        .expect("estate open")
        .setting(EstatePreferenceKey::Maintenance.as_str())
        .expect("setting read");
    assert_eq!(raw.as_deref(), Some("off"));
    for key in preference_seed_keys()
        .into_iter()
        .filter(|key| *key != EstatePreferenceKey::Maintenance)
    {
        let value = coord
            .provisioned_preference(&handle, key)
            .expect("provisioned after migration");
        assert_eq!(value, EstatePreferenceValue::On);
    }
    let stamp = EstateFormatStore::new(Arc::clone(&storage))
        .read_if_present()
        .expect("read_if_present");
    assert_eq!(stamp, Some(EstateFormatVersion::V1_9), "capsule stamps V1_9 even when a value is pre-set");
}

// ---------------------------------------------------------------------------
// G3 FactExtractor absent reads as Nuextract; Apple is accepted; On is refused
// ---------------------------------------------------------------------------

#[test]
fn g3_fact_extractor_absent_reads_nuextract_apple_accepted_on_refused() {
    let (coord, handle, _) = make_estate();

    // Absent → default Nuextract.
    let absent = coord
        .provisioned_preference(&handle, EstatePreferenceKey::FactExtractor)
        .expect("provisioned_preference");
    assert_eq!(absent, EstatePreferenceValue::Nuextract);

    // Write Apple and read it back.
    coord
        .provision_preference(&handle, EstatePreferenceKey::FactExtractor, EstatePreferenceValue::Apple, 0)
        .expect("provision Apple");
    let stored = coord
        .provisioned_preference(&handle, EstatePreferenceKey::FactExtractor)
        .expect("provisioned_preference after set");
    assert_eq!(stored, EstatePreferenceValue::Apple);

    // On is outside allowed values for FactExtractor — must be refused.
    let result = coord.provision_preference(
        &handle,
        EstatePreferenceKey::FactExtractor,
        EstatePreferenceValue::On,
        0,
    );
    assert!(result.is_err(), "On must be refused for FactExtractor");
}

// ---------------------------------------------------------------------------
// ADR-027: the chest switches are never seeded and read Off when absent
// ---------------------------------------------------------------------------

#[test]
fn chest_switches_are_unseeded_and_default_off() {
    let (coord, handle, _storage) = make_estate();
    let chest_keys = [
        EstatePreferenceKey::ChestContradictionCandidates,
        EstatePreferenceKey::ChestRecallDiversity,
    ];
    for key in &chest_keys {
        assert_eq!(key.default_value(), EstatePreferenceValue::Off);
        assert_eq!(key.allowed_values(), &[EstatePreferenceValue::On, EstatePreferenceValue::Off]);
        assert!(!preference_seed_keys().contains(key), "{} is never seeded", key.as_str());
    }
    coord.run_preference_seed_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).expect("capsule succeeded");
    for key in &chest_keys {
        let raw = coord.preference_table(&handle).expect("estate open").setting(key.as_str()).expect("setting read");
        assert!(raw.is_none(), "the migration leaves {} absent", key.as_str());
        assert_eq!(coord.provisioned_preference(&handle, *key).expect("read"), EstatePreferenceValue::Off);
    }
    // Setting one on is an ordinary preference write; the other stays off.
    coord
        .provision_preference(&handle, EstatePreferenceKey::ChestRecallDiversity, EstatePreferenceValue::On, 0)
        .expect("provision");
    assert_eq!(
        coord.provisioned_preference(&handle, EstatePreferenceKey::ChestRecallDiversity).expect("read"),
        EstatePreferenceValue::On
    );
    assert_eq!(
        coord.provisioned_preference(&handle, EstatePreferenceKey::ChestContradictionCandidates).expect("read"),
        EstatePreferenceValue::Off
    );
}
