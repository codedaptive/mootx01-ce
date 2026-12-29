// codechi:test zit
// Test C: restricted decoy content must not influence admissible ordering or
// count.

use super::support::{admissible_frame, default_request, index_drawer, make_corpus, open_one, restricted_frame, NOW};
use crate::attached_corpus::register_attached;

// ---------------------------------------------------------------------------
// C. Content-oracle invariance: restricted decoy content must not influence
//    admissible ordering or count (RD-01 §F2 — Rust content-sort tiebreak).
//
// Two separate estates with identical admissible drawers but different restricted
// decoy content. Both decoys match the query so they appear in BM25 results. A
// large limit (10 >> 4 total candidates) prevents the pre-truncation slot-stealing
// pre-existing oracle, so this test purely isolates the content-sort tiebreak path:
// if the decoy's content were admitted to locus_content_by_id (the bug), its
// tiebreak key could change the pre-fusion BM25 ranks of admissible items, altering
// which admissible content appears in which position. After the fix, only
// frame-admissible content enters locus_content_by_id, so decoy content cannot
// influence admissible ranking or count.
// ---------------------------------------------------------------------------

#[test]
fn c_restricted_decoy_content_does_not_influence_admissible_ordering() {
    let shared_contents = [
        "oracle canary alpha fact",
        "oracle canary beta fact",
        "oracle canary gamma fact",
    ];

    // --- Estate A: restricted decoy with content IDENTICAL to the first
    // admissible drawer ("oracle canary alpha fact"). In the BUGGY code, this
    // decoy's content enters locus_content_by_id via the unframed get_drawers
    // call, giving da and the decoy the same tiebreak key. The stable sort then
    // orders them by original BM25 return position (determined by ID comparison)
    // rather than by content, potentially flipping their relative ranks compared
    // to the fixed path. ---
    let (mut coord_a, h_a) = open_one("oracle-c-a");
    let corpus_a = make_corpus(&coord_a, &h_a);

    for (i, c) in shared_contents.iter().enumerate() {
        let d = coord_a.capture(&h_a, admissible_frame(c), NOW + i as i64).expect("capture");
        index_drawer(&corpus_a, &d.id, NOW + i as i64);
    }
    // Decoy A: identical to the first admissible drawer — maximum tiebreak collision.
    let decoy_a = coord_a
        .capture(&h_a, restricted_frame("oracle canary alpha fact"), NOW + 10)
        .expect("capture decoy a");
    index_drawer(&corpus_a, &decoy_a.id, NOW + 10);
    register_attached(&mut coord_a, &h_a, corpus_a);

    // Use limit=10 >> 4 total candidates so pre-truncation slot-stealing cannot
    // fire. Any ordering difference between estates is purely from tiebreak changes.
    let result_a = coord_a
        .recall_scored(&h_a, default_request("oracle canary", 10), NOW + 20)
        .expect("recall a");
    let contents_a: Vec<String> = result_a.hits.iter()
        .filter_map(|hh| hh.drawer.as_ref().map(|d| d.content.clone()))
        .collect();

    // --- Estate B: restricted decoy with different content ("oracle canary
    // zeta fact") — still matches the query so it appears in BM25 results, but
    // its content key differs from estate A, yielding a different tiebreak
    // position if the bug were present. ---
    let (mut coord_b, h_b) = open_one("oracle-c-b");
    let corpus_b = make_corpus(&coord_b, &h_b);

    for (i, c) in shared_contents.iter().enumerate() {
        let d = coord_b.capture(&h_b, admissible_frame(c), NOW + i as i64).expect("capture");
        index_drawer(&corpus_b, &d.id, NOW + i as i64);
    }
    // Decoy B: different content — same query match, different tiebreak key.
    let decoy_b = coord_b
        .capture(&h_b, restricted_frame("oracle canary zeta fact"), NOW + 10)
        .expect("capture decoy b");
    index_drawer(&corpus_b, &decoy_b.id, NOW + 10);
    register_attached(&mut coord_b, &h_b, corpus_b);

    let result_b = coord_b
        .recall_scored(&h_b, default_request("oracle canary", 10), NOW + 20)
        .expect("recall b");
    let contents_b: Vec<String> = result_b.hits.iter()
        .filter_map(|hh| hh.drawer.as_ref().map(|d| d.content.clone()))
        .collect();

    // Same count: both estates must return all 3 admissible drawers. The decoy
    // is restricted and must not appear in either result.
    assert_eq!(
        contents_a.len(), contents_b.len(),
        "count must be invariant to restricted decoy content; A={}, B={}",
        contents_a.len(), contents_b.len()
    );
    assert_eq!(
        contents_a.len(), 3,
        "all 3 admissible drawers must be present; got: {:?}",
        contents_a
    );

    // Same content in same order: changing the restricted decoy's content must
    // not alter which admissible drawers are returned or their ordering.
    assert_eq!(
        contents_a, contents_b,
        "admissible hit order must be invariant to restricted decoy content; A={:?}, B={:?}",
        contents_a, contents_b
    );
}
