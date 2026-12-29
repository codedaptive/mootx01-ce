//! Shared setup for the 1.6 -> 1.7 vacuum tests: the fixture rows, a stamped in-memory
//! estate, and the counters and readers the tests share.

use std::collections::BTreeMap;
use std::sync::Arc;

use corpus_kit::CLAIMS_CONSUMER;
use engram_lib::Engram;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};
use synapsekit::engine::payload::{VectorKind, VectorPayload};
use synapsekit::{SpanVectorInput, VectorRepresentationClaims, VectorRepresentationKey, VectorStore};

pub(super) const NOW: i64 = 1_756_000_000_000; // millis
pub(super) const MODEL: &str = "corpus-deterministic-v1";
const VERSION: &str = "1.0.0";

fn binary_payload(fill: u8) -> VectorPayload {
    VectorPayload {
        kind: VectorKind::Binary,
        dim: 256,
        bytes: vec![fill; 32],
        scale: None,
    }
}

fn span(index: u32, int8: Vec<i8>) -> SpanVectorInput {
    SpanVectorInput {
        index,
        int8,
        scale: 1.0,
        start_word: 0,
        end_word: 3,
        content_version: "cv".to_string(),
    }
}

/// Write the fixture rows through the store's own writers: two binary rows
/// (kind 0, lane 0), two float rows (kind 1, lane 1), two span rows (kind 2)
/// under the Arctic model id, one raw hnsw_graph row, and the corpus-kit
/// claims on lanes 0 and 1.
pub(super) fn seed_rows(storage: &Arc<dyn Storage>) {
    storage
        .migrate(&VectorStore::schema_declaration())
        .expect("vector schema");
    storage
        .migrate(&VectorRepresentationClaims::schema_declaration())
        .expect("claims schema");
    let store = VectorStore::new(Arc::clone(storage), None);
    store.add_payload("i1", 0, &binary_payload(0x0F), MODEL, VERSION, NOW).unwrap();
    store.add_payload("i2", 0, &binary_payload(0xF0), MODEL, VERSION, NOW).unwrap();
    store.add_payload("i1", 1, &VectorPayload::from_f32(&[1.0, 0.0]), MODEL, VERSION, NOW).unwrap();
    store.add_payload("i2", 1, &VectorPayload::from_f32(&[0.0, 1.0]), MODEL, VERSION, NOW).unwrap();
    store
        .write_span_vectors("i1", "arctic-embed-s-w60", "1", &[span(0, vec![1, 2]), span(1, vec![3, 4])], NOW)
        .unwrap();
    store.flush().unwrap();
    let mut graph: BTreeMap<String, TypedValue> = BTreeMap::new();
    graph.insert("model_id".into(), TypedValue::Text(MODEL.into()));
    graph.insert("node_idx".into(), TypedValue::Int(0));
    graph.insert("node_id".into(), TypedValue::Text("i1".into()));
    graph.insert("layer".into(), TypedValue::Int(0));
    graph.insert("neighbours".into(), TypedValue::Blob(vec![1, 0, 0, 0]));
    graph.insert("generation".into(), TypedValue::Int(0));
    storage.row_store().insert("hnsw_graph", graph).expect("hnsw_graph row");
    let claims = VectorRepresentationClaims::new(Arc::clone(storage));
    for lane in [0u32, 1u32] {
        claims
            .register_claim(CLAIMS_CONSUMER, &VectorRepresentationKey::new(MODEL, VERSION, lane), NOW)
            .expect("claim");
    }
}

pub(super) fn kind_count(storage: &Arc<dyn Storage>, kind: i64) -> usize {
    storage
        .row_store()
        .count(
            "vectors",
            Some(&StoragePredicate::Eq(Column::new("vectors", "kind"), TypedValue::Int(kind))),
        )
        .expect("count vectors")
}

pub(super) fn graph_count(storage: &Arc<dyn Storage>) -> usize {
    storage.row_store().count("hnsw_graph", None).expect("count hnsw_graph")
}

pub(super) fn claim_lanes(storage: &Arc<dyn Storage>) -> Vec<u32> {
    VectorRepresentationClaims::new(Arc::clone(storage))
        .claims(CLAIMS_CONSUMER)
        .expect("claims")
        .iter()
        .map(|key| key.vector_index)
        .collect()
}

pub(super) fn ordered_ids(storage: &Arc<dyn Storage>) -> Vec<String> {
    let store = VectorStore::new(Arc::clone(storage), None);
    store
        .find_nearest(&Engram::new(0x0F0F_0F0F_0F0F_0F0F, 0x0F0F_0F0F_0F0F_0F0F, 0x0F0F_0F0F_0F0F_0F0F, 0x0F0F_0F0F_0F0F_0F0F), MODEL, 10)
        .expect("find_nearest")
        .into_iter()
        .map(|m| m.item_id)
        .collect()
}

pub(super) fn read_stamp(storage: &Arc<dyn Storage>) -> EstateFormatVersion {
    EstateFormatStore::new(Arc::clone(storage))
        .read_if_present()
        .expect("read format version")
        .expect("version must be set")
}

/// Open an in-memory estate stamped at `stamp_version` carrying the fixture rows.
pub(super) fn make_estate(
    stamp_version: EstateFormatVersion,
) -> (
    EstateCoordinator,
    genius_locus_kit::handle::EstateHandle,
    Arc<dyn Storage>,
) {
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("InMemoryDrawerStore::new"));
    let storage: Arc<dyn Storage> = store
        .storage()
        .expect("InMemoryDrawerStore exposes storage");
    seed_rows(&storage);
    EstateFormatStore::new(Arc::clone(&storage))
        .stamp(stamp_version, NOW)
        .expect("stamp estate format");
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(
            Arc::clone(&store) as Arc<dyn DrawerStore>,
            OwnerCredentials::new("mig17-test-owner"),
            0,
            100,
        )
        .expect("EstateCoordinator::open");
    (coord, handle, storage)
}
