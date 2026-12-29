// codechi:test rit
//! The float-table scan matches the resident index on random and tied vectors, and
//! reads an item wider than a page whole.

use super::*;

#[test]
fn float_table_scan_matches_resident_index_on_random_vectors() {
    let mut source = FloatSource(0xC0FFEE);
    let corpus = build_corpus(30, false, &mut source, |s| s.vector(8));
    let probe = source.vector(8);
    assert_scan_matches_resident_index(&corpus, &probe);
}

#[test]
fn float_table_scan_matches_resident_index_on_tied_vectors() {
    // Small integer coordinates make many distances equal exactly, with
    // different payload bytes; the duplicated half makes more tie exactly
    // down to the payload. The order inside every tie is the payload hash,
    // then the item id (SPEC B-13).
    let mut source = FloatSource(0x7135_0042);
    let grid = |s: &mut FloatSource| -> Vec<f32> {
        (0..4).map(|_| (s.next_float() * 2.5).round()).collect()
    };
    let corpus = build_corpus(8, true, &mut source, grid);
    for probe in [vec![1.0f32, 1.0, 0.0, 0.0], vec![0.0, 0.0, 0.0, 0.0], vec![2.0, -1.0, 1.0, 0.0]] {
        assert_scan_matches_resident_index(&corpus, &probe);
    }
}

#[test]
fn float_table_scan_item_wider_than_a_page_is_read_whole() {
    // One item holds more vectors than a page: the page holds nothing but
    // that item, so it is fetched whole and the scan moves on from it.
    let dir = tempfile::tempdir().expect("scratch");
    let store = sqlite_store(&dir, "wide.db", ResidencyHint::DiskBacked);
    let mut source = FloatSource(0x31DE);
    let mut batch = Vec::new();
    for vector_index in 0..9u32 {
        batch.push(float_input("wide-item", vector_index, &source.vector(6)));
    }
    for i in 0..4 {
        batch.push(float_input(&format!("narrow-{i}"), 0, &source.vector(6)));
        batch.push(float_input(&format!("zz-after-{i}"), 0, &source.vector(6)));
    }
    store.add_payloads(&batch).expect("add_payloads");
    let probe = source.vector(6);

    store.set_float_scan_page_rows_for_testing(0);
    let reference = store
        .find_nearest_float(&probe, SCAN_MODEL, 100, FloatMetric::L2)
        .expect("reference scan");
    assert_eq!(reference.len(), batch.len(), "every stored vector is ranked");
    for rows in [1usize, 2, 3, 4] {
        store.set_float_scan_page_rows_for_testing(rows);
        let paged = store
            .find_nearest_float(&probe, SCAN_MODEL, 100, FloatMetric::L2)
            .expect("paged scan");
        assert_eq!(pairs(&paged), pairs(&reference), "page rows={rows}");
    }
}
