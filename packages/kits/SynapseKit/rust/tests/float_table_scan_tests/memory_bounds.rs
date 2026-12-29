// codechi:test zit
//! The float-table scan's peak memory is a page, its allocations per row stay bounded,
//! and the scoring seam allocates nothing per row.

use super::*;

#[test]
fn float_table_scan_peak_memory_is_a_page_not_the_table() {
    let dir = tempfile::tempdir().expect("scratch");
    let (store, probe) = shape_fixture(&dir, SHAPE_ROWS);
    let table_payload_bytes = SHAPE_ROWS * SHAPE_DIM * 4;

    let (hits, measured) = alloc_probe::measure(|| {
        store.find_nearest_float(&probe, SCAN_MODEL, 10, FloatMetric::Cosine).expect("scan")
    });

    assert_eq!(hits.len(), 10);
    println!(
        "float table scan: {} rows, peak {} live bytes, {} allocations",
        SHAPE_ROWS, measured.peak_live_bytes, measured.allocations
    );
    assert!(
        measured.peak_live_bytes < table_payload_bytes / 2,
        "the scan held {} bytes live at its peak; the table's payload is {} bytes, so the scan \
         materialised the table instead of reading it a page at a time",
        measured.peak_live_bytes,
        table_payload_bytes
    );
}

#[test]
fn float_table_scan_allocations_per_row_stay_bounded() {
    const ROWS: usize = 200;
    let dir = tempfile::tempdir().expect("scratch");
    let (store, probe) = shape_fixture(&dir, ROWS);

    let (hits, measured) = alloc_probe::measure(|| {
        store.find_nearest_float(&probe, SCAN_MODEL, 10, FloatMetric::Cosine).expect("scan")
    });

    assert_eq!(hits.len(), 10);
    // The scan itself allocates nothing per candidate (the top-k seam test
    // proves that exactly). What remains per row is the storage layer's row
    // bookkeeping: a column map with its names, the item id text and the
    // payload blob. Decoding each row to a fresh vector and key costs about
    // 29 allocations a row; the bound leaves room for the storage layer's
    // share and nothing for a per-candidate copy.
    let bound = ROWS * 12;
    assert!(
        measured.allocations <= bound,
        "{} allocations for {} rows ({:.1} a row); the bound is 12 a row",
        measured.allocations,
        ROWS,
        measured.allocations as f64 / ROWS as f64
    );
}

// MARK: - The scoring seam allocates nothing per row

#[test]
fn float_table_scan_scoring_seam_allocates_nothing_per_row() {
    // The seam is everything the scan does to a row once the storage layer
    // has handed it over: score the payload bytes, offer the key to the
    // bounded top-k. The rows below are built before the measurement, as the
    // storage layer builds them before the scan sees them.
    const ROWS: usize = 2_000;
    const DIM: usize = 64;
    const K: usize = 10;
    let mut source = FloatSource(0x5EA7);
    let probe = source.vector(DIM);
    let payloads: Vec<Vec<u8>> = (0..ROWS)
        .map(|_| source.vector(DIM).iter().flat_map(|x| x.to_le_bytes()).collect())
        .collect();
    // Same-length ids: a displaced entry's buffer is reused for the newcomer
    // only when the newcomer's id fits it.
    let item_ids: Vec<String> = (0..ROWS).map(|i| format!("item-{i:07}")).collect();

    for metric in [FloatMetric::Cosine, FloatMetric::L2, FloatMetric::Dot] {
        for nearest in [true, false] {
            let mut top = FloatScanTopK::new(K, nearest);
            // The first K offers fill the list (and size the id buffers): not measured.
            for i in 0..K {
                let d = distance_from_bytes(&probe, &payloads[i], metric);
                top.offer(d, &payloads[i], &item_ids[i], 0);
            }
            let ((), measured) = alloc_probe::measure(|| {
                for i in K..ROWS {
                    let d = distance_from_bytes(&probe, &payloads[i], metric);
                    top.offer(d, &payloads[i], &item_ids[i], 0);
                }
            });
            assert_eq!(top.len(), K);
            assert_eq!(
                measured.allocations, 0,
                "{metric:?} nearest={nearest}: scoring {} rows made {} allocations",
                ROWS - K,
                measured.allocations
            );
        }
    }
}
