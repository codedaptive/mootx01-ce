//! The parity fixtures: the corpus, the decoy rows, the page sizes and the check
//! that a table scan returns the resident float index's list.

use super::*;

// MARK: - Result parity with the resident float index

/// The model whose rows share the item ids of `SCAN_MODEL` in the parity
/// fixtures, so a scan that leaked across models would show.
const DECOY_MODEL: &str = "decoy-model";

/// One stored vector of a parity fixture.
pub(super) struct CorpusRow {
    item_id: String,
    vector_index: u32,
    floats: Vec<f32>,
}

/// Item ids that sort differently by number, by text and by byte: the keyset
/// paging resumes on the storage layer's own ordering, so the ids must
/// exercise it.
fn corpus_item_id(i: usize) -> String {
    match i % 11 {
        3 => format!("Item {i}"),
        7 => format!("\u{e9}clair-{i:03}"),
        _ => format!("item-{i:03}"),
    }
}

/// A corpus of `items` items. Every third item carries three vectors and
/// every fifth carries two, so items span page boundaries. `make_vector`
/// builds each vector from the source; items `i` and `i + items / 2` share
/// the vector of vector index 0 when `duplicates` is set, so distances tie
/// exactly and the payload hash, then the item id, decide the order.
pub(super) fn build_corpus(
    items: usize,
    duplicates: bool,
    source: &mut FloatSource,
    mut make_vector: impl FnMut(&mut FloatSource) -> Vec<f32>,
) -> Vec<CorpusRow> {
    let mut rows: Vec<CorpusRow> = Vec::new();
    for i in 0..items {
        let vectors = if i % 3 == 0 { 3 } else if i % 5 == 0 { 2 } else { 1 };
        for vector_index in 0..vectors {
            let floats = if duplicates && i >= items / 2 && vector_index == 0 {
                rows.iter()
                    .find(|r| r.item_id == corpus_item_id(i - items / 2) && r.vector_index == 0)
                    .expect("the first half is already built")
                    .floats
                    .clone()
            } else {
                make_vector(source)
            };
            rows.push(CorpusRow { item_id: corpus_item_id(i), vector_index, floats });
        }
    }
    rows
}

/// Write `corpus` into `store` under `SCAN_MODEL`, with a decoy row of a
/// different model under every item id.
pub(super) fn fill_store(store: &VectorStore, corpus: &[CorpusRow]) {
    let mut batch: Vec<VectorPayloadInput> = Vec::new();
    for row in corpus {
        batch.push(float_input(&row.item_id, row.vector_index, &row.floats));
        if row.vector_index == 0 {
            // The decoy sits at the probe's own position, so a scan that read it
            // would rank it first.
            let mut decoy = float_input(&row.item_id, 0, &row.floats);
            decoy.model_id = DECOY_MODEL.to_string();
            batch.push(decoy);
        }
    }
    store.add_payloads(&batch).expect("add_payloads");
}

pub(super) fn pairs(matches: &[VectorMatch]) -> Vec<(String, i32)> {
    matches.iter().map(|m| (m.item_id.clone(), m.distance)).collect()
}

/// Page sizes the parity checks run the scan at: a page per row, pages that
/// cut multi-vector items mid-way, and the byte-budget default (0).
pub(super) const PAGE_ROWS: [usize; 5] = [1, 2, 3, 5, 0];

/// Run every metric, both directions and several `k` against a diskBacked
/// store (the table scan) and a ramResident store (the resident float index)
/// holding the same corpus, at every page size, and require the same
/// ordered list.
pub(super) fn assert_scan_matches_resident_index(corpus: &[CorpusRow], probe: &[f32]) {
    let dir = tempfile::tempdir().expect("scratch");
    let scan_store = sqlite_store(&dir, "scan.db", ResidencyHint::DiskBacked);
    let index_store = sqlite_store(&dir, "index.db", ResidencyHint::RamResident);
    fill_store(&scan_store, corpus);
    fill_store(&index_store, corpus);

    let total = corpus.len();
    for metric in [FloatMetric::Cosine, FloatMetric::L2, FloatMetric::Dot] {
        for k in [1usize, 4, 9, total + 5] {
            let from_index = index_store
                .find_nearest_float(probe, SCAN_MODEL, k, metric)
                .expect("resident nearest");
            let from_index_far = index_store
                .find_farthest_float(probe, SCAN_MODEL, k, metric)
                .expect("resident farthest");
            assert!(
                index_store.float_index_resident(SCAN_MODEL),
                "the ramResident store must answer from the resident index, or the parity proves nothing"
            );
            assert_eq!(from_index.len(), k.min(total));
            for rows in PAGE_ROWS {
                scan_store.set_float_scan_page_rows_for_testing(rows);
                let scanned = scan_store
                    .find_nearest_float(probe, SCAN_MODEL, k, metric)
                    .expect("scan nearest");
                assert_eq!(
                    pairs(&scanned),
                    pairs(&from_index),
                    "nearest, {metric:?}, k={k}, page rows={rows}"
                );
                let scanned_far = scan_store
                    .find_farthest_float(probe, SCAN_MODEL, k, metric)
                    .expect("scan farthest");
                assert_eq!(
                    pairs(&scanned_far),
                    pairs(&from_index_far),
                    "farthest, {metric:?}, k={k}, page rows={rows}"
                );
                assert!(scanned.iter().all(|m| m.model_id == SCAN_MODEL));
            }
        }
    }
    assert!(!scan_store.float_index_resident(SCAN_MODEL), "the diskBacked store must scan the table");
}
