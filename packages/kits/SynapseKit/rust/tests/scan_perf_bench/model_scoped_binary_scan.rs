//! The model-scoped binary scan bench.

use super::*;

#[test]
#[ignore]
fn model_scoped_binary_scan_bench() {
    let rows = env_usize("SCAN_BENCH_ROWS", 15_000);
    let models = env_usize("SCAN_BENCH_MODELS", 3);
    let runs = env_usize("SCAN_BENCH_RUNS", 15);
    let k = 10;

    let scratch = tempfile::Builder::new().prefix("synapsekit-bench-").tempdir().expect("scratch");
    let path = scratch.path().join("binary_scan_bench.db");
    let storage = sqlite_storage(&path.to_string_lossy(), ResidencyHint::RamResident);
    storage.open(&VectorStore::schema_declaration()).expect("open schema");
    let sidecar = scratch.path().join("binary_scan_bench.vec");
    let store = VectorStore::new(storage, Some(sidecar));

    let ids = model_ids(models);
    let mut rng = SplitMix64(0xB1A5_C0DE);
    for chunk_start in (0..rows).step_by(5000) {
        let mut batch = Vec::new();
        for i in chunk_start..(chunk_start + 5000).min(rows) {
            for id in &ids {
                let e = Engram::new(rng.next(), rng.next(), rng.next(), rng.next());
                batch.push(VectorPayloadInput {
                    item_id: format!("item-{i:07}"),
                    vector_index: 0,
                    payload: VectorPayload::from_engram(&e),
                    model_id: id.clone(),
                    model_version: "1".to_string(),
                    filed_at_ms: FILED_AT,
                });
            }
        }
        store.add_payloads(&batch).expect("add_payloads");
    }
    let probe = Engram::new(rng.next(), rng.next(), rng.next(), rng.next());

    // The first query builds the resident index; time it apart from the scans.
    let t_build = Instant::now();
    store.find_nearest(&probe, &ids[0], k).expect("first query");
    let build_ms = t_build.elapsed().as_secs_f64() * 1000.0;

    let mut times = Vec::new();
    for _ in 0..runs {
        let t = Instant::now();
        let hits = store.find_nearest(&probe, &ids[0], k).expect("scan");
        times.push(t.elapsed().as_secs_f64() * 1000.0);
        assert_eq!(hits.len(), k);
    }
    let (median, min) = median_and_min_ms(&mut times);
    println!(
        "SCAN_BENCH binary-model-scoped-scan models={models} rows_per_model={rows} slots={} \
         first_query_build_ms={build_ms:.1} runs={runs} median_ms={median:.3} min_ms={min:.3}",
        rows * models
    );
}
