//! The float-table scan bench.

use super::*;

#[test]
#[ignore]
fn float_table_scan_bench() {
    let rows = env_usize("SCAN_BENCH_ROWS", 10_000);
    let dim = env_usize("SCAN_BENCH_DIM", 128);
    let models = env_usize("SCAN_BENCH_MODELS", 3);
    let runs = env_usize("SCAN_BENCH_RUNS", 15);
    let k = 10;

    let scratch = tempfile::Builder::new().prefix("synapsekit-bench-").tempdir().expect("scratch");
    let path = scratch.path().join("float_scan_bench.db").to_string_lossy().to_string();
    let storage = sqlite_storage(&path, ResidencyHint::DiskBacked);
    // Threshold far above the corpus: no HNSW graph is involved in a table scan.
    let store = VectorStore::open_with_hnsw_threshold(storage, 1_000_000).expect("open store");

    let ids = model_ids(models);
    let mut rng = SplitMix64(0x5CA7_9E2F);
    let t_fill = Instant::now();
    for chunk_start in (0..rows).step_by(1000) {
        let mut batch = Vec::new();
        for i in chunk_start..(chunk_start + 1000).min(rows) {
            for id in &ids {
                let floats: Vec<f32> = (0..dim).map(|_| rng.unit()).collect();
                batch.push(VectorPayloadInput {
                    item_id: format!("item-{i:07}"),
                    vector_index: 0,
                    payload: VectorPayload::from_f32(&floats),
                    model_id: id.clone(),
                    model_version: "1".to_string(),
                    filed_at_ms: FILED_AT,
                });
            }
        }
        store.add_payloads(&batch).expect("add_payloads");
    }
    let fill_s = t_fill.elapsed().as_secs_f64();
    let probe: Vec<f32> = (0..dim).map(|_| rng.unit()).collect();

    for metric in [FloatMetric::Cosine, FloatMetric::L2, FloatMetric::Dot] {
        // Warm the page cache and SQLite statement cache; not timed.
        store.find_nearest_float(&probe, &ids[0], k, metric).expect("warm scan");
        let mut times = Vec::new();
        for _ in 0..runs {
            let t = Instant::now();
            let hits = store.find_nearest_float(&probe, &ids[0], k, metric).expect("scan");
            times.push(t.elapsed().as_secs_f64() * 1000.0);
            assert_eq!(hits.len(), k);
        }
        let (median, min) = median_and_min_ms(&mut times);
        let (_, probe_stats) = alloc_probe::measure(|| {
            store.find_nearest_float(&probe, &ids[0], k, metric).expect("measured scan")
        });
        println!(
            "SCAN_BENCH float-table-scan metric={metric:?} models={models} rows_per_model={rows} dim={dim} \
             fill_s={fill_s:.1} runs={runs} median_ms={median:.2} min_ms={min:.2} \
             allocations={} peak_live_bytes={}",
            probe_stats.allocations, probe_stats.peak_live_bytes
        );
    }
}
