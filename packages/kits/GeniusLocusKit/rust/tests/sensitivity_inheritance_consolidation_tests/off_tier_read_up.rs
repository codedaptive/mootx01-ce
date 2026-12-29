// codechi:test rit
//! Off-tier adjective levels read up in consolidation (LOCUSKIT_SPEC § B-8c).

use std::sync::Arc;

use genius_locus_kit::brain::consolidation_cycle::ConsolidationConfig;
use genius_locus_kit::EstateCoordinator;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::DrawerFeatureFlags;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use corpus_kit::EmbeddingModelConfig;
use crate::attached_corpus::{attached_corpus, register_attached};
use persistence_kit::inmemory::InMemoryStorage;
use uuid::Uuid;
use synapsekit::vector_store::VectorStore;

use super::support::{capture_with_sensitivity, sweep, CLUSTER_BODIES, DAY, NOW};

// ── Off-tier levels read up (LOCUSKIT_SPEC § B-8c) ───────────────────────
//
// Consolidation reads every adjective level up (R-TGT-CEIL): a constituent stored at the off-tier raw 40 counts as Secret,
// never as Normal. After a normal cluster consolidates, one constituent's
// stored raw becomes 40; the repair prologue on the next sweep promotes the
// vague drawer to Secret (raw 48). The downward decode read 40 as Normal and
// left the vague drawer at Normal. Swift twin:
// `offTierConstituentReadsUpInConsolidation`.
#[test]
fn consolidation_reads_an_off_tier_constituent_as_secret() {
    use persistence_kit::predicate::StoragePredicate;
    use persistence_kit::storage::Storage;
    use persistence_kit::types::{Column, TypedValue};
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(storage.clone(), NOW, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(store, OwnerCredentials::new("sens-consolidation-tests"), 0, 100)
        .expect("open estate");
    let vs_storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    coord.register_vector_store(&handle, Arc::new(VectorStore::open(vs_storage).expect("VectorStore::open")));
    let corpus = attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Deterministic]);
    register_attached(&mut coord, &handle, corpus);
    let aged = NOW + 91 * DAY;
    for body in CLUSTER_BODIES.iter() {
        capture_with_sensitivity(&coord, &handle, body, AdjectiveSensitivity::Normal, NOW);
    }
    assert_eq!(sweep(&coord, &handle, aged, &ConsolidationConfig::default()), 1,
        "setup: cluster must consolidate to one vague item");
    let estate = coord.estate_for(&handle).expect("estate");
    let vague = estate.all_drawers().expect("all_drawers").into_iter()
        .find(|d| (d.operational_bitmap & DrawerFeatureFlags::IS_VAGUE) != 0)
        .expect("vague drawer");
    assert_eq!(vague.adjective_sensitivity(), AdjectiveSensitivity::Normal, "setup: an all-normal vague drawer");

    // A foreign or corrupt write leaves one constituent at off-tier raw 40.
    let constituent = estate.constituent_ids_for_vague_item(&vague.id).expect("constituents")
        .into_iter().next().expect("one constituent");
    storage.row_store().update("drawers",
        std::collections::BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(40 << 6))]),
        &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(constituent))).expect("overwrite");

    let report = coord
        .consolidation_sweep_report(&handle, aged + DAY, &ConsolidationConfig::default(), None)
        .expect("sweep report");
    assert_eq!(report.repaired_items, 1, "the repair prologue promotes the vague drawer");
    let repaired = estate.get_drawer(&vague.id).expect("read").expect("vague drawer");
    assert_eq!(repaired.adjective_bitmap >> 6 & 63, AdjectiveSensitivity::Secret.raw_value(),
        "the vague drawer carries Secret, the read-up tier of raw 40");
}
