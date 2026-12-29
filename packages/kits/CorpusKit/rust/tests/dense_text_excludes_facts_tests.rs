// codechi:test zit
//! Whole-content vector lanes embed the record's dense text, not its keyword supplement.

use crate::dense_text::{open, record, NOW};

#[test]
fn per_record_index_embeds_verbatim_text_not_facts() {
    let (engine, seen) = open(vec![record("a", None)]);
    assert!(engine.index_content("a", NOW).unwrap());
    assert_eq!(&*seen.lock().unwrap(), &["plain words"]);
}

#[test]
fn dense_composition_text_still_embedded_when_set() {
    let (engine, seen) = open(vec![record("a", Some("dense words"))]);
    assert!(engine.index_content("a", NOW).unwrap());
    assert_eq!(&*seen.lock().unwrap(), &["dense words"]);
}

#[test]
fn keyword_lane_keeps_the_supplement() {
    let (engine, _) = open(vec![record("a", None)]);
    assert!(engine.index_content("a", NOW).unwrap());
    let hits = engine.bm25_top_k("louvre", 10).unwrap();
    assert_eq!(hits.into_iter().map(|(id, _)| id).collect::<Vec<_>>(), vec!["a"]);
}
