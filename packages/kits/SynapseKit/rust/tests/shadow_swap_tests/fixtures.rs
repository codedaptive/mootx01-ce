//! Store, storage and float-vector fixtures the shadow-swap tests share.

use super::*;

// ── Storage and store helpers ─────────────────────────────────────────────────

fn make_sqlite_storage(path: &str) -> Arc<dyn Storage> {
    let cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string(),
            busy_timeout_secs: 5.0,
        },
    );
    Arc::new(SqliteStorage::new(cfg).expect("open SQLite storage"))
}

pub(super) fn open_store(path: &str) -> VectorStore {
    let storage = make_sqlite_storage(path);
    VectorStore::open_with_hnsw_threshold(storage, HNSW_THRESHOLD)
        .expect("open VectorStore")
}

/// `open_store` under `ResidencyHint::DiskBacked`: float queries take the
/// table scan, and a publish still installs a graph.
pub(super) fn open_store_disk_backed(path: &str) -> VectorStore {
    let mut cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string(),
            busy_timeout_secs: 5.0,
        },
    );
    cfg.residency_hint = ResidencyHint::DiskBacked;
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg).expect("open SQLite storage"));
    VectorStore::open_with_hnsw_threshold(storage, HNSW_THRESHOLD)
        .expect("open VectorStore")
}

/// A fresh SQLite path inside its own scratch directory. The caller binds
/// the returned `TempDir` for the whole test: dropping it, on return or on
/// panic, removes the database together with its `-wal` / `-shm` files and
/// the `.vectors.vec` sidecar the store derives from the path.
pub(super) fn tmp_db() -> (tempfile::TempDir, String) {
    let scratch = tempfile::Builder::new()
        .prefix("synapsekit-test-")
        .tempdir()
        .expect("create scratch dir");
    let path = scratch
        .path()
        .join(format!("vk_sw_{}.db", Uuid::new_v4()))
        .to_string_lossy()
        .to_string();
    (scratch, path)
}

/// Insert `count` float32 vectors tagged with model MODEL_A, seed-deterministic.
pub(super) fn insert_float_vectors(store: &VectorStore, count: usize, seed: u64) {
    let mut rng = SplitMix64SW::new(seed);
    for i in 0..count {
        let floats: Vec<f32> = (0..4).map(|_| rng.next_f32() * 2.0 - 1.0).collect();
        store
            .add_payload(&format!("item-{i}"), 0, &VectorPayload::from_f32(&floats),
                MODEL_A, "v1", FILED_AT)
            .expect("add float payload");
    }
}

/// Insert `count` float32 vectors with item IDs having the given prefix.
pub(super) fn insert_float_vectors_prefixed(store: &VectorStore, count: usize, seed: u64, prefix: &str) {
    let mut rng = SplitMix64SW::new(seed);
    for i in 0..count {
        let floats: Vec<f32> = (0..4).map(|_| rng.next_f32() * 2.0 - 1.0).collect();
        store
            .add_payload(&format!("{prefix}-{i}"), 0, &VectorPayload::from_f32(&floats),
                MODEL_A, "v1", FILED_AT)
            .expect("add float payload");
    }
}

/// Build a VectorPayloadInput for a float vector.
pub(super) fn float_input(item_id: &str, floats: &[f32]) -> VectorPayloadInput {
    VectorPayloadInput {
        item_id: item_id.to_string(),
        vector_index: 0,
        payload: VectorPayload::from_f32(floats),
        model_id: MODEL_A.to_string(),
        model_version: "v2".to_string(),
        filed_at_ms: FILED_AT + 1,
    }
}

/// The ids of the `k` rows of `rows` nearest `probe` under cosine, ranked from
/// the rows' own vectors, so the exact path's answer is checked against an
/// independent ranking and not against another store query. The rows are
/// random vectors, so no two of the top `k` tie.
pub(super) fn exact_cosine_top(rows: &[(String, Vec<f32>)], probe: &[f32], k: usize) -> Vec<String> {
    let norm = |v: &[f32]| v.iter().map(|x| x * x).sum::<f32>().sqrt();
    let cosine = |v: &[f32]| v.iter().zip(probe).map(|(a, b)| a * b).sum::<f32>() / (norm(v) * norm(probe));
    let mut ranked: Vec<(&String, f32)> = rows.iter().map(|(id, v)| (id, cosine(v))).collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    ranked.into_iter().take(k).map(|(id, _)| id.clone()).collect()
}
