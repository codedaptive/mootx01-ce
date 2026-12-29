use std::sync::Arc;

use corpus_kit_providers::default_ensemble;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit_migrations::MigrationChainExt;
use persistence_kit::inmemory::InMemoryStorage;
use queuekit::{PersistenceKitBackend, QueueBackend, QueueKit};

#[test]
fn ledger_three_legacy_estate_reaches_current_through_upgrade_estate() {
    let mut estate = crate::legacy_estate::make_legacy_estate(
        &["Keep this drawer through the corpus upgrade."], false, false);
    let now = crate::support::NOW;
    let format = EstateFormatStore::new(Arc::clone(&estate.storage));
    format.stamp(EstateFormatVersion::V1_0, now).unwrap();
    assert_eq!(estate.storage.current_schema_version_for("CorpusKit").unwrap(), 3);
    let queue_storage = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    PersistenceKitBackend::open_schema(queue_storage.as_ref()).unwrap();
    let queue: QueueKit<Box<dyn QueueBackend>> = QueueKit::new(Box::new(PersistenceKitBackend::new(queue_storage)));
    let admission = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
    estate.coord.upgrade_estate(&estate.handle, Some(&admission), &queue, now, default_ensemble()).unwrap();
    assert_eq!(format.read_if_present().unwrap(), Some(EstateFormatVersion::V1_19));
    assert_eq!(estate.storage.current_schema_version_for("CorpusKit").unwrap(), 4);
    for (kit_id, version) in [
        ("CorpusKitIndexState", 5), ("CorpusKitProviderCoverage", 1), ("CorpusKitProviderConfiguration", 1),
        ("InvertedIndexStore", 1), ("CorpusKitBasis", 5), ("CorpusKitCounts", 4), ("CorpusKitAttached", 17),
    ] {
        assert_eq!(estate.storage.current_schema_version_for(kit_id).unwrap(), version, "{kit_id}");
    }
    assert!(!estate.storage.table_exists("chunks").unwrap());
}
