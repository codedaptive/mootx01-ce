//! Shared setup of the swap-retry gates (8 to 12) and the load flip-epoch gate (13).

use super::*;

// ── Gates 8 to 10: a swap retries an abandoned rebuild ───────────

/// How many rebuild attempts the counting probe re-arms itself for. Above
/// the swap's three attempts, so a swap that ran more of them counts more.
pub(super) const PROBE_CAP: usize = 8;

/// The vector of the serving row the probe writes on attempt `n`, distinct
/// per attempt and absent from the seeded and swapped rows.
pub(super) fn attempt_vector(n: usize) -> Vec<f32> {
    SplitMix64 { state: 0x0351_2026_1024_0000 + n as u64 }.unit_vector()
}

/// Arm a probe at the `Rebuild` site that counts every rebuild attempt in
/// `attempts`. On each of the first `interfere` attempts it also writes one
/// serving row of `MODEL` (`written-during-attempt-<n>`) between the
/// attempt's table read and its install, which bumps the model's HNSW
/// membership, so that attempt abandons. The seam is one-shot: the probe
/// re-arms itself for the next attempt, up to `PROBE_CAP` attempts. The hook
/// runs with the state lock released, so it can write and re-arm.
pub(super) fn arm_rebuild_probe(store: &VectorStore, attempts: Arc<std::sync::atomic::AtomicUsize>, interfere: usize) {
    store.arm_hnsw_install_interleave(HnswInstallSite::Rebuild, move |s| {
        let n = attempts.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
        if n <= interfere {
            s.add_payload(&format!("written-during-attempt-{n}"), 0, &VectorPayload::from_f32(&attempt_vector(n)),
                MODEL, "2", FILED_AT + 1)
                .expect("interleaved write");
        }
        if n < PROBE_CAP {
            arm_rebuild_probe(s, attempts, interfere);
        }
    });
}

/// What a probed swap left: the store, the swapped rows' vectors by item id,
/// the rebuild attempts the swap ran, and the model's build count before it.
pub(super) struct ProbedSwap {
    pub(super) _scratch: tempfile::TempDir,
    pub(super) store: VectorStore,
    pub(super) swapped: std::collections::HashMap<String, Vec<f32>>,
    pub(super) attempts: usize,
    pub(super) builds_before: u32,
}

/// Seed the serving corpus with a resident graph and write `COUNT` rows
/// (`swapped-<i>`) into a new shadow generation of `MODEL`, ready to publish.
/// Returns the store with the swapped rows' vectors by item id; the caller
/// binds the returned `TempDir` for the whole test.
pub(super) fn stage_swap() -> (tempfile::TempDir, VectorStore, std::collections::HashMap<String, Vec<f32>>) {
    let (scratch, store, _) = seed();
    store.begin_shadow_generation(&[MODEL]).expect("begin shadow");
    let mut rng = SplitMix64 { state: 0x0351_5A4B_2026_1024 };
    let mut swapped = std::collections::HashMap::new();
    let mut batch = Vec::with_capacity(COUNT);
    for i in 0..COUNT {
        let v = rng.unit_vector();
        let id = format!("swapped-{i}");
        batch.push(shadow_input(&id, &v));
        swapped.insert(id, v);
    }
    store.add_payloads(&batch).expect("shadow batch");
    (scratch, store, swapped)
}

/// Stage a swap of `MODEL`, arm the counting probe with `interfere`
/// interfering attempts, and publish the shadow.
pub(super) fn swap_with_probe(interfere: usize) -> ProbedSwap {
    let (scratch, store, swapped) = stage_swap();
    let builds_before = store.hnsw_build_count_for(MODEL);
    let attempts = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    arm_rebuild_probe(&store, attempts.clone(), interfere);
    store.publish_shadow_generation(&[MODEL]).expect("publish");
    let attempts = attempts.load(std::sync::atomic::Ordering::SeqCst);
    ProbedSwap { _scratch: scratch, store, swapped, attempts, builds_before }
}

/// The top hit of `probe` under cosine.
pub(super) fn top_hit(store: &VectorStore, probe: &[f32]) -> Option<String> {
    store.find_nearest_float(probe, MODEL, 5, FloatMetric::Cosine).expect("query")
        .first().map(|h| h.item_id.clone())
}

// ── Gate 11: each swap attempt takes a fresh flip epoch ──────────

/// The model gate 11 publishes from inside the swap's first rebuild attempt.
pub(super) const OTHER_MODEL: &str = "hnsw-install-guard-other-model";

/// Rows gates 11 and 13 write into `OTHER_MODEL`'s shadow generation, so the
/// flip they publish carries rows.
pub(super) const OTHER_COUNT: usize = 3;

/// Begin a shadow generation of `OTHER_MODEL` and write `OTHER_COUNT` rows into
/// it, so a publish of `OTHER_MODEL` commits a flip that carries rows. Returns
/// the shadow generation the publish will make serving. The flip touches no
/// row of `MODEL`, so it leaves `MODEL`'s membership stamp as it was and moves
/// the flip epoch alone.
pub(super) fn stage_other_shadow(store: &VectorStore) -> i64 {
    let other_shadow = store.begin_shadow_generation(&[OTHER_MODEL]).expect("begin other shadow")[OTHER_MODEL];
    let mut rng = SplitMix64 { state: 0x0351_0E90_2026_1024 };
    let other_batch: Vec<VectorPayloadInput> = (0..OTHER_COUNT)
        .map(|i| VectorPayloadInput {
            item_id: format!("other-{i}"),
            vector_index: 0,
            payload: VectorPayload::from_f32(&rng.unit_vector()),
            model_id: OTHER_MODEL.to_string(),
            model_version: "1".to_string(),
            filed_at_ms: FILED_AT + 1,
        })
        .collect();
    store.add_payloads(&other_batch).expect("other shadow batch");
    other_shadow
}

// ── Gate 13: a load installs nothing across a publish flip ───────────────

/// How many publish flips are open on `store` right now.
pub(super) fn flips_open(store: &VectorStore) -> u32 {
    store.state.lock().expect("state lock").registry_flips_open
}

/// The ids of the `k` seeded rows nearest `probe` under cosine, computed from
/// the seeded vectors alone, so the exact path's answer is checked against an
/// independent ranking and not against another store query. The seeded rows
/// are random unit vectors, so no two of the top `k` tie.
pub(super) fn exact_cosine_top(vectors: &std::collections::HashMap<String, Vec<f32>>, probe: &[f32], k: usize) -> Vec<String> {
    let norm = |v: &[f32]| v.iter().map(|x| x * x).sum::<f32>().sqrt();
    let cosine = |v: &[f32]| v.iter().zip(probe).map(|(a, b)| a * b).sum::<f32>() / (norm(v) * norm(probe));
    let mut ranked: Vec<(&String, f32)> = vectors.iter().map(|(id, v)| (id, cosine(v))).collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    ranked.into_iter().take(k).map(|(id, _)| id.clone()).collect()
}
