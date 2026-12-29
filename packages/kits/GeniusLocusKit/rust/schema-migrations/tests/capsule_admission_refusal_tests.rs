use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::{
    migrate_derivation_coordination, migrate_derivation_quality_rank, migrate_fact_canonical_values,
    migrate_grant_wire_form, migrate_matrix_records, migrate_posture_declaration_stamp,
    migrate_template_mask, migrate_tombstone_shared_rows, migrate_wing_lexicon,
    FactExtractionSettingMigrationExt, IndexCompositionColumnDropMigrationExt,
    PreferenceSeedMigrationExt, SharedContentMigrationExt, StorageLedgerKitIdMigrationExt,
    WholeRecordFloatVacuumMigrationExt,
};
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::{inmemory::InMemoryStorage, Storage};

use crate::estate_format_write_log::CountingStorage;

const NOW: i64 = 1_790_600_000_000;

type Refusal = fn(&mut EstateCoordinator, &EstateHandle, Arc<dyn Storage>) -> String;

#[test]
fn capsule_entries_refuse_without_admission_before_any_read_or_write() {
    let entries: [(&str, Refusal); 18] = [
        ("matrix", |_, _, s| migrate_matrix_records(s, None, "estate", NOW, Default::default()).unwrap_err().to_string()),
        ("wing lexicon", |_, _, s| migrate_wing_lexicon(s, None, NOW).unwrap_err().to_string()),
        ("canonical values", |_, _, s| migrate_fact_canonical_values(s, None, NOW).unwrap_err().to_string()),
        ("coordination", |_, _, s| migrate_derivation_coordination(s, None, NOW).unwrap_err().to_string()),
        ("template mask", |_, _, s| migrate_template_mask(s, None, NOW).unwrap_err().to_string()),
        ("quality rank", |_, _, s| migrate_derivation_quality_rank(s, None, NOW).unwrap_err().to_string()),
        ("grant wire form", |_, _, s| migrate_grant_wire_form(s, None, NOW).unwrap_err().to_string()),
        ("tombstone", |_, _, s| migrate_tombstone_shared_rows(s, None, NOW).unwrap_err().to_string()),
        ("posture", |_, _, s| migrate_posture_declaration_stamp(s, None, NOW).unwrap_err().to_string()),
        ("ledger rewrite", |c, h, _| c.rewrite_storage_ledger_kit_ids(h, None).unwrap_err().to_string()),
        ("ledger kit ids", |c, h, _| c.run_storage_ledger_kit_id_migration(h, None, NOW).unwrap_err().to_string()),
        ("column drop", |c, h, _| c.run_index_composition_column_drop_migration(h, None, NOW).unwrap_err().to_string()),
        ("float vacuum", |c, h, _| c.run_whole_record_float_vacuum_migration(h, None, NOW).unwrap_err().to_string()),
        ("fact extraction", |c, h, _| c.run_fact_extraction_setting_migration(h, None, NOW).unwrap_err().to_string()),
        ("preference seed", |c, h, _| c.run_preference_seed_migration(h, None, NOW).unwrap_err().to_string()),
        ("shared content", |c, h, _| c.run_shared_content_migration(h, None, NOW, vec![EmbeddingModelConfig::Deterministic])
            .unwrap_err().to_string()),
        ("clear parked", |c, h, _| c.clear_parked_shared_content_migration(h, None, NOW).unwrap_err().to_string()),
        ("dark lane", |_, _, s| EstateCoordinator::shared_content_lane_must_stay_dark(&s, None, None).unwrap_err().to_string()),
    ];
    let (storage, log) = CountingStorage::wrap(Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4())));
    let drawers = InMemoryDrawerStore::with_dyn_storage(Arc::clone(&storage), NOW, None).unwrap();
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::V1_4, NOW).unwrap();
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(Arc::new(drawers), OwnerCredentials::new("capsule-refusal"), 0, 100).unwrap();
    for (entry, refusal) in entries {
        log.clear();
        assert_eq!(refusal(&mut coord, &handle, Arc::clone(&storage)),
            "schema upgrade refused: not admitted by the upgrader; run mootx01 upgrade", "{entry}");
        assert_eq!((log.tables_read(), log.attempts()), (vec![], vec![]), "{entry}");
    }
}
