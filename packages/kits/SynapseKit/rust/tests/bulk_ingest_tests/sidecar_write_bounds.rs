// codechi:test zit
//! Bulk import and single-add loops bound and defer their sidecar writes.

use super::*;

// ── (a) O(n²)-shape regression: sidecar writes are O(batches), not O(N) ──────

/// Import N=500 binary vectors sidecar-backed through the batch API and
/// assert the sidecar was written O(batches) times, not O(N). A per-row shape
/// (whole-sidecar rewrite per row) would write ~2N times, so `writes <= 3` cannot
/// hold for N=500.
#[test]
fn bulk_import_sidecar_write_count_is_bounded_by_batches() {
    let scratch = scratch_dir();
    let db = tmp_db(scratch.path());
    let side = tmp_vec(scratch.path());
    let storage = sqlite_storage(&db.to_string_lossy());
    open_schema(&storage);
    let store = VectorStore::new(storage, Some(side.clone()));

    let n = 500usize;
    let batch: Vec<VectorPayloadInput> = (0..n).map(binary_input).collect();

    let start = Instant::now();
    store.add_payloads(&batch).expect("add_payloads");
    let elapsed = start.elapsed();

    let writes = store.sidecar_write_count();
    assert!(
        writes <= 3,
        "sidecar written {writes} times for one batch of {n} — expected O(batches), per-row shape would be ~{}",
        2 * n
    );
    assert!(elapsed.as_secs() < 60, "N={n} bulk ingest took {elapsed:?}");
    println!(
        "[BULK-INGEST] N={n} sidecar-backed batch: writes={writes} elapsed={:.3}s",
        elapsed.as_secs_f64()
    );

    // Correctness: exact self-match ranks distance 0.
    let matches = store.find_nearest(&engram(7), "minilm", 1).expect("find");
    assert_eq!(matches.first().map(|m| m.item_id.as_str()), Some("chunk-7"));
    assert_eq!(matches.first().map(|m| m.distance), Some(0));
}

/// Single-add write-behind loop: the sidecar is NOT written per row. Before
/// flush only the one-time first-use rebuild has run (O(1), independent of N);
/// flush adds at most one write.
#[test]
fn single_add_loop_defers_sidecar_writes_until_flush() {
    let scratch = scratch_dir();
    let db = tmp_db(scratch.path());
    let side = tmp_vec(scratch.path());
    let storage = sqlite_storage(&db.to_string_lossy());
    open_schema(&storage);
    let store = VectorStore::new(storage, Some(side.clone()));

    let n = 500usize;
    for i in 0..n {
        store
            .add_vector(&format!("chunk-{i}"), &engram(i), "minilm", "1.0.0", FILED_AT)
            .expect("add_vector");
    }
    let before = store.sidecar_write_count();
    assert!(
        before <= 2,
        "write-behind single-add must not write per row; got {before} for N={n} (per-row shape would be ~{})",
        2 * n
    );
    store.flush().expect("flush");
    let after = store.sidecar_write_count();
    assert!(after <= before + 1, "flush adds at most one write; got {after}");
    println!("[BULK-INGEST] single-add loop N={n}: writes before flush={before} after flush={after}");
}
