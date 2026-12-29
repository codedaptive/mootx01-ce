use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::MigrationChainExt;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::SchemaDeclaration;

#[test]
fn corpus_attached_15_upgrades_to_17_from_format_1_10() {
    let now = 1_700_000_000_000;
    let scratch = crate::scratch::ScratchDir::new("attached-upgrade");
    let store = SqliteDrawerStore::from_path(&scratch.file("estate.sqlite"), now, None, 5.0).unwrap();
    let storage = store.storage().unwrap();
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::V1_10, now).unwrap();
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(
        Arc::new(store) as Arc<dyn DrawerStore>, OwnerCredentials::new("attached-upgrade"), 0, i64::MAX,
    ).unwrap();
    let components = corpus_kit::attached_component_declarations();
    let historical = SchemaDeclaration::new("CorpusKitAttached", 15, components.iter().flat_map(|component| {
        component.tables.clone()
    }).filter(|table| table.name != "corpus_provider_basis_meta").collect())
        .with_indices(components.iter().flat_map(|component| {
            component.indices.clone()
        }).filter(|index| index.name != "idx_corpus_index_state_shared_rows_retained").collect());
    storage.migrate(&historical).unwrap();
    assert_eq!(storage.current_schema_version_for("CorpusKitAttached").unwrap(), 15);
    assert_eq!(corpus_kit::attached_declaration().version, 17);
    let token = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
    let admitted = genius_locus_kit_migrations::upgrade_storage(&storage, Some(&token)).unwrap();
    let result = coord.continue_upgrade(
        &handle, admitted, Some(&token), &crate::upgrade_queue::upgrade_queue(), now, vec![EmbeddingModelConfig::Deterministic],
    );
    assert!(result.is_ok(), "continue_upgrade failed: {result:?}");
    for (kit_id, version) in [
        ("CorpusKitIndexState", 5), ("CorpusKitProviderCoverage", 1), ("CorpusKitProviderConfiguration", 1),
        ("InvertedIndexStore", 1), ("CorpusKitBasis", 5), ("CorpusKitCounts", 4), ("CorpusKitAttached", 17),
    ] {
        assert_eq!(storage.current_schema_version_for(kit_id).unwrap(), version, "{kit_id}");
    }
    coord.close(&handle).unwrap();
}
