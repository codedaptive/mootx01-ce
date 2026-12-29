// codechi:test rit
// (d) leave-one-out: nulling one signal removes only that signal's votes.

use std::collections::HashMap;

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::recall::{RecallEvidencePath, RecallShape};

use crate::attached_corpus::register_attached;

use super::CONTENTS;
use super::support::{cap_frame, hybrid_req, make_corpus, make_vector_store, open_one, NOW};

/// Open an estate with captured drawers wired to a deterministic corpus + vector
/// store and subject lines set per entry. Used when the test needs deterministic
/// (score, subject) ordering — without subjects all items tie on subject ("") and
/// their mutual order is unspecified by design (ruling 3, DECISION_SCORE_TRANSPARENT_ORDERING_2026-08-24).
/// Returns the coordinator, handle, and drawer ids in capture order.
fn estate_with_drawers_and_subjects(
    contents: &[&str],
    subjects: &[&str],
) -> (
    EstateCoordinator,
    genius_locus_kit::handle::EstateHandle,
    Vec<String>,
) {
    let (mut coord, h) = open_one();
    let corpus = make_corpus(&coord, &h);
    let vector_store = make_vector_store();
    let mut ids = Vec::new();
    for (content, subject) in contents.iter().zip(subjects.iter()) {
        let mut frame = cap_frame(content);
        frame.subject = Some(subject.to_string());
        let drawer = coord.capture(&h, frame, NOW).expect("capture");
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
        let engram = corpus.embed(&drawer.content).expect("embed");
        vector_store
            .add_vector(&drawer.id, &engram, &corpus.model_id(), "1", NOW)
            .expect("add_vector");
        ids.push(drawer.id);
    }
    register_attached(&mut coord, &h, corpus);
    coord.register_vector_store(&h, vector_store);
    (coord, h, ids)
}

// (d) leave-one-out: nulling one signal removes only that signal's votes, and the
//     fusion stays deterministic.
//
// Each fixture drawer must have a distinct subject so that the (score DESC, subject ASC)
// secondary sort key resolves ties deterministically. Without subjects all items have
// subject="" and their mutual order is unspecified by design (ruling 3,
// DECISION_SCORE_TRANSPARENT_ORDERING_2026-08-24), making the two recall_scored calls
// produce different orderings due to HashMap iteration variation in candidate buffers.
const LEAVE_ONE_OUT_SUBJECTS: [&str; 3] = ["subject-a", "subject-b", "subject-c"];
#[test]
fn leave_one_out_nulls_single_signal() {
    let (coord, h, _) = estate_with_drawers_and_subjects(&CONTENTS, &LEAVE_ONE_OUT_SUBJECTS);
    let query = "mango fruit recall";

    let mut w = HashMap::new();
    w.insert("hamming".to_string(), 0.0);
    let a = coord
        .recall_scored(&h, hybrid_req(query, Some(RecallShape::new(w.clone(), None))), NOW + 1)
        .expect("recall a");
    let b = coord
        .recall_scored(&h, hybrid_req(query, Some(RecallShape::new(w, None))), NOW + 1)
        .expect("recall b");

    let a_ids: Vec<_> = a.hits.iter().map(|x| x.id.clone()).collect();
    let b_ids: Vec<_> = b.hits.iter().map(|x| x.id.clone()).collect();
    assert_eq!(a_ids, b_ids, "leave-one-out fusion must be deterministic");
    for (x, y) in a.hits.iter().zip(b.hits.iter()) {
        assert_eq!(x.score.final_score, y.score.final_score, "finals must be deterministic");
    }
    for hit in &a.hits {
        let non_hamming = hit.sources.contains(&RecallEvidencePath::LocusBitmap)
            || hit.sources.contains(&RecallEvidencePath::CorpusBm25);
        assert!(
            non_hamming,
            "with hamming nulled, no surviving hit may rely on hamming alone; {} sources={:?}",
            hit.id, hit.sources
        );
    }
}
