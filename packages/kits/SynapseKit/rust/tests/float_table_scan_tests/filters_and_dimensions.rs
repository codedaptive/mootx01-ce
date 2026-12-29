// codechi:test rit
//! An accepting filter matches the filtered resident result; only vectors of the
//! probe's dimension are ranked.

use super::*;

#[test]
fn float_table_scan_accepting_filter_matches_filtered_resident_result() {
    let mut source = FloatSource(0xACCE_97);
    let corpus = build_corpus(50, false, &mut source, |s| s.vector(8));
    let probe = source.vector(8);
    let dir = tempfile::tempdir().expect("scratch");
    let scan_store = sqlite_store(&dir, "scan.db", ResidencyHint::DiskBacked);
    let index_store = sqlite_store(&dir, "index.db", ResidencyHint::RamResident);
    fill_store(&scan_store, &corpus);
    fill_store(&index_store, &corpus);

    // Accept a scattered subset of the item ids.
    let accepted = |item_id: &str| item_id.bytes().map(u32::from).sum::<u32>() % 3 != 0;
    for metric in [FloatMetric::Cosine, FloatMetric::L2, FloatMetric::Dot] {
        let everything = index_store
            .find_nearest_float(&probe, SCAN_MODEL, corpus.len() + 5, metric)
            .expect("resident ranking");
        let expected: Vec<(String, i32)> = pairs(&everything)
            .into_iter()
            .filter(|(item_id, _)| accepted(item_id))
            .take(7)
            .collect();
        assert_eq!(expected.len(), 7, "the fixture accepts enough items");
        for rows in PAGE_ROWS {
            scan_store.set_float_scan_page_rows_for_testing(rows);
            let scanned = scan_store
                .find_nearest_float_accepting(&probe, SCAN_MODEL, 7, metric, &accepted)
                .expect("accepting scan");
            assert_eq!(pairs(&scanned), expected, "{metric:?}, page rows={rows}");
        }
    }
}

#[test]
fn float_table_scan_ranks_only_vectors_of_the_probe_dimension() {
    // A vector of another width cannot be compared with the probe; the scan
    // leaves it out rather than padding it.
    let dir = tempfile::tempdir().expect("scratch");
    let store = sqlite_store(&dir, "dims.db", ResidencyHint::DiskBacked);
    let mut source = FloatSource(0xD1);
    let mut batch = Vec::new();
    for i in 0..6 {
        batch.push(float_input(&format!("wide-{i}"), 0, &source.vector(8)));
    }
    store
        .add_payloads(&[float_input("odd-width", 0, &source.vector(3))])
        .expect("add the odd-width vector");
    store.add_payloads(&batch).expect("add_payloads");
    assert!(
        store.get_payload("odd-width", 0, SCAN_MODEL).expect("read back").is_some(),
        "the odd-width vector is stored, so leaving it out is the scan's doing"
    );
    let probe = source.vector(8);

    for rows in [1usize, 0] {
        store.set_float_scan_page_rows_for_testing(rows);
        let hits = store
            .find_nearest_float(&probe, SCAN_MODEL, 20, FloatMetric::Cosine)
            .expect("scan");
        let ids: Vec<&str> = hits.iter().map(|m| m.item_id.as_str()).collect();
        assert_eq!(hits.len(), 6, "page rows={rows}: {ids:?}");
        assert!(!ids.contains(&"odd-width"), "page rows={rows}: {ids:?}");
    }
}
