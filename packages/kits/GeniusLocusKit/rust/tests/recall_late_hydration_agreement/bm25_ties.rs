// codechi:test rit
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallScoring};
use locus_kit::drawer_id_mint::set_sequential_drawer_ids;
use locus_kit::filter::HydrationLevel;

use super::support::{labelled, request, span_ledger, NOW};

#[test]
// slow: both hydration modes use the shared 200-row ledger whose pinned BM25 tie order includes d180.
fn b_bm25_ties_order_by_body_at_structured_and_bitmap_only() {
    set_sequential_drawer_ids(true);
    let (coord, h, ids) = span_ledger();
    set_sequential_drawer_ids(false);
    let want = ["d0", "d108", "d144", "d180", "d36", "d72", "d100", "d136", "d172", "d28"];
    let mut now = NOW + 1000;
    for mode in [GLKRecallMode::CorpusOnly, GLKRecallMode::Hybrid] {
        for level in [HydrationLevel::Structured, HydrationLevel::BitmapOnly] {
            let result = coord.recall_scored(&h,
                request(mode, GLKRecallScoring::Raw, level, 10, "ledger reconciled clerk"), now).expect("recall");
            now += 100_000;
            let hits = labelled(&result, &ids);
            assert_eq!(hits.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>(), want, "{mode:?} {level:?}");
            assert!(hits.iter().all(|(_, body)| !body), "{mode:?} {level:?}: the rows carry no body");
        }
    }
}
