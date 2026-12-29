//! A migrated (1.7 -> 1.8) estate runs no fact extraction: the capsule seeds
//! `fact_extraction = "off"` and a real coordinator's duty extracts nothing.

use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit_migrations::FactExtractionSettingMigrationExt;
use locus_kit::drawer_store::DrawerStore;

const NOW: i64 = 1_790_000_000_000; // millis since epoch

#[test]
fn migrated_estate_fact_extraction_is_off() {
    let (mut kit, handle, store) = crate::fact_extraction_off_support::estate();
    let storage = store.storage().unwrap();
    EstateFormatStore::new(storage).stamp(EstateFormatVersion::V1_7, NOW).unwrap();
    kit.run_fact_extraction_setting_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).unwrap();
    assert_eq!(kit.preference_table(&handle).unwrap().setting("fact_extraction").unwrap().as_deref(), Some("off"));
    crate::fact_extraction_off_support::assert_extraction_off(&mut kit, &handle, store.as_ref());
}
