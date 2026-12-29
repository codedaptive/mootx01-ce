//! Shared setup of the install-guard tests: the seeded corpus, its RNG and the lane helpers.

use super::*;

pub(super) const MODEL: &str = "hnsw-install-guard-model";

pub(super) const DIM: usize = 8;

pub(super) const COUNT: usize = 20; // > threshold (10)
pub(super) const THRESHOLD: u32 = 10;

pub(super) const FILED_AT: i64 = 1_700_000_000;

/// SplitMix64 RNG for reproducible vector generation (same algorithm as the
/// Swift twin's `SplitMix64IG`).
pub(super) struct SplitMix64 {
    pub(super) state: u64,
}

impl SplitMix64 {
    pub(super) fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Uniform f32 in [-1, 1].
    pub(super) fn next_f32(&mut self) -> f32 {
        let bits = (self.next() >> 33) as u32;
        let f = bits as f32 / u32::MAX as f32;
        f * 2.0 - 1.0
    }

    /// A unit-norm vector of dimension `DIM`.
    pub(super) fn unit_vector(&mut self) -> Vec<f32> {
        let mut v: Vec<f32> = (0..DIM).map(|_| self.next_f32()).collect();
        let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm > 0.0 {
            for x in &mut v {
                *x /= norm;
            }
        }
        v
    }
}

/// Open a fresh SQLite store under `hnsw_threshold` at a scratch path and
/// write the `COUNT` seeded float rows. Returns the store with every seeded
/// vector by item id; the caller binds the returned `TempDir` for the whole
/// test.
pub(super) fn seed_corpus(hnsw_threshold: u32) -> (tempfile::TempDir, VectorStore, std::collections::HashMap<String, Vec<f32>>) {
    let scratch = tempfile::Builder::new().prefix("synapsekit-test-").tempdir().expect("create scratch dir");
    let db = scratch.path().join(format!("vk_install_guard_{}.db", Uuid::new_v4()));
    let mut cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: db.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 },
    );
    cfg.residency_hint = ResidencyHint::RamResident;
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg).expect("open SQLite"));
    let store = VectorStore::open_with_hnsw_threshold(storage, hnsw_threshold).expect("open store");
    let mut rng = SplitMix64 { state: 0x0330_2026_1022_B13D };
    let mut vectors = std::collections::HashMap::new();
    for i in 0..COUNT {
        let v = rng.unit_vector();
        let id = format!("item-{i}");
        store.add_payload(&id, 0, &VectorPayload::from_f32(&v), MODEL, "1", FILED_AT)
            .expect("seed float row");
        vectors.insert(id, v);
    }
    (scratch, store, vectors)
}

/// Seed `COUNT` float rows, rebuild so a graph is resident and persisted, and
/// return the store with every seeded vector by item id. The caller binds the
/// returned `TempDir` for the whole test.
pub(super) fn seed() -> (tempfile::TempDir, VectorStore, std::collections::HashMap<String, Vec<f32>>) {
    let (scratch, store, vectors) = seed_corpus(THRESHOLD);
    store.rebuild_hnsw_index(MODEL).expect("seed rebuild");
    assert!(store.hnsw_index_resident(MODEL), "setup: the rebuild must leave a graph resident");
    assert!(store.hnsw_graph_row_count(MODEL).expect("graph rows") > 0,
        "setup: the rebuild must persist a topology");
    (scratch, store, vectors)
}

/// A vector absent from the seeded corpus, written by the interleave.
pub(super) fn fresh_vector() -> Vec<f32> {
    SplitMix64 { state: 0x0330_F00D_2026_1022 }.unit_vector()
}

pub(super) fn ids(hits: &[VectorMatch]) -> Vec<String> {
    hits.iter().map(|h| h.item_id.clone()).collect()
}

/// The query answered from the HNSW graph: one resident, carrying the
/// serving generation this query recorded as served.
pub(super) fn assert_served_from_graph(store: &VectorStore, context: &str) {
    let serving_gen = store.serving_generation(MODEL).expect("serving generation");
    assert!(store.hnsw_index_resident(MODEL),
        "{context}: the query must run on the HNSW path, a graph resident");
    assert_eq!(store.last_served_graph_generation(MODEL), Some(serving_gen),
        "{context}: the resident graph must carry the serving generation it answered with");
}

pub(super) const THIRD_MODEL: &str = "hnsw-install-guard-third-model";

pub(super) fn build_lane(store: &VectorStore, model: &str) {
    store.add_payload(&format!("old-{model}"), 0, &VectorPayload::from_f32(&fresh_vector()),
        model, "1", FILED_AT).expect("seed model");
    store.find_nearest_float(&fresh_vector(), model, 10, FloatMetric::Cosine).expect("build lane");
    assert!(store.float_index_resident(model), "setup: exact lane must be resident");
}

pub(super) fn stage_models(store: &VectorStore, models: &[&str]) {
    store.begin_shadow_generation(models).expect("begin shadow");
    for model in models {
        store.add_payload(&format!("new-{model}"), 0, &VectorPayload::from_f32(&fresh_vector()),
            model, "2", FILED_AT + 1).expect("stage shadow row");
    }
}

pub(super) fn participant_publish(store: &VectorStore, models: &[&str]) {
    store.with_shadow_mutation_transaction(
        |rows| store.publish_shadow_registry_into(models, rows), |error| error,
    ).expect("participant publish");
}

// ── Gate 5: a shadow batch keeps the serving lanes resident ──────────────

/// One float row of `MODEL` at vector index 0, written while the model's
/// shadow generation is building, so it lands in the shadow.
pub(super) fn shadow_input(item_id: &str, vector: &[f32]) -> VectorPayloadInput {
    VectorPayloadInput {
        item_id: item_id.to_string(),
        vector_index: 0,
        payload: VectorPayload::from_f32(vector),
        model_id: MODEL.to_string(),
        model_version: "2".to_string(),
        filed_at_ms: FILED_AT + 1,
    }
}

/// The serving model's live float count, as the HNSW lane holds it.
pub(super) fn live_float_count(store: &VectorStore) -> Option<u32> {
    store.state.lock().expect("state lock").live_float_counts.get(MODEL).copied()
}
