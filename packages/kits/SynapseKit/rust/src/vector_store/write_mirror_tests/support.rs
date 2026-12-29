//! Shared setup of the write-mirror tests: constants, the RNG, stores and seeded corpora.

use super::*;

pub(super) const MODEL: &str = "write-mirror-model";

pub(super) const DIM: usize = 8;

pub(super) const COUNT: usize = 20; // > threshold (10)
pub(super) const THRESHOLD: u32 = 10;

/// An HNSW threshold no query reaches, so every query takes the exact index.
pub(super) const EXACT_THRESHOLD: u32 = 1_000;

pub(super) const FILED_AT: i64 = 1_700_000_000;

/// The key every gate writes to.
pub(super) const KEY: &str = "item-3";

/// Binary rows seeded by the float-over-binary gates.
pub(super) const BINARY_COUNT: usize = 10;

/// SplitMix64 RNG for reproducible vector generation (same algorithm as the
/// Swift twin's `SplitMix64WM`).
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

/// The vector the first interleaved write puts at the key.
pub(super) fn vector_a() -> Vec<f32> {
    SplitMix64 { state: 0x0352_A000_2026_1022 }.unit_vector()
}

/// The vector the second interleaved write puts at the key.
pub(super) fn vector_b() -> Vec<f32> {
    SplitMix64 { state: 0x0352_B000_2026_1022 }.unit_vector()
}

/// The engram the binary rows carry at item `i`.
pub(super) fn engram(i: usize) -> Engram {
    let s = (i as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    Engram::new(s, s.wrapping_mul(3), s.wrapping_mul(5), s.wrapping_mul(7))
}

/// A store over a fresh SQLite file at a scratch path under `hnsw_threshold`.
/// The caller binds the returned `TempDir` for the whole test.
pub(super) fn open_store(hnsw_threshold: u32) -> (tempfile::TempDir, VectorStore) {
    let scratch = tempfile::Builder::new().prefix("synapsekit-test-").tempdir().expect("create scratch dir");
    let db = scratch.path().join(format!("vk_write_mirror_{}.db", Uuid::new_v4()));
    let mut cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: db.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 },
    );
    cfg.residency_hint = ResidencyHint::RamResident;
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg).expect("open SQLite"));
    let store = VectorStore::open_with_hnsw_threshold(storage, hnsw_threshold).expect("open store");
    (scratch, store)
}

/// Seed `COUNT` float rows under `hnsw_threshold`; return the store and
/// every seeded vector by item id.
pub(super) fn seed_corpus(hnsw_threshold: u32) -> (tempfile::TempDir, VectorStore, std::collections::HashMap<String, Vec<f32>>) {
    let (scratch, store) = open_store(hnsw_threshold);
    let mut rng = SplitMix64 { state: 0x0352_2026_1022_B13D };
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

/// Seed the float rows, rebuild so a graph is resident and persisted, and run
/// one query so the exact float index is resident beside it.
pub(super) fn seed_graph() -> (tempfile::TempDir, VectorStore, std::collections::HashMap<String, Vec<f32>>) {
    let (scratch, store, vectors) = seed_corpus(THRESHOLD);
    store.rebuild_hnsw_index(MODEL).expect("seed rebuild");
    store.find_nearest_float(&vectors["item-0"], MODEL, 5, FloatMetric::Cosine).expect("setup query");
    assert!(store.hnsw_index_resident(MODEL), "setup: the rebuild must leave a graph resident");
    assert!(store.float_index_resident(MODEL), "setup: the query must build the float index");
    (scratch, store, vectors)
}

/// Seed the float rows under `EXACT_THRESHOLD` and run one query so the exact
/// float index is resident.
pub(super) fn seed_exact() -> (tempfile::TempDir, VectorStore, std::collections::HashMap<String, Vec<f32>>) {
    let (scratch, store, vectors) = seed_corpus(EXACT_THRESHOLD);
    store.find_nearest_float(&vectors["item-0"], MODEL, 5, FloatMetric::Cosine).expect("setup query");
    assert!(store.float_index_resident(MODEL), "setup: the query must build the exact index");
    (scratch, store, vectors)
}

/// Seed `BINARY_COUNT` binary rows and run one query so the binary index is
/// built and serves the key.
pub(super) fn seed_binary() -> (tempfile::TempDir, VectorStore) {
    let (scratch, store) = open_store(THRESHOLD);
    for i in 0..BINARY_COUNT {
        store.add_payload(&format!("item-{i}"), 0, &VectorPayload::from_engram(&engram(i)), MODEL, "1", FILED_AT)
            .expect("seed binary row");
    }
    let hits = store.find_nearest(&engram(3), MODEL, BINARY_COUNT).expect("setup query");
    assert!(hits.first().is_some_and(|h| h.item_id == KEY && h.distance == 0),
        "setup: the binary index must serve the key; got {:?}", ids(&hits));
    (scratch, store)
}
