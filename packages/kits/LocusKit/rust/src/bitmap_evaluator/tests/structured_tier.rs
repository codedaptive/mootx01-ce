// codechi:test zit
use super::super::*;
use super::support::*;

// -----------------------------------------------------------------
// Structured tier
// -----------------------------------------------------------------

#[test]
fn in_room_and_in_wing_filters() {
    let store = make_store();
    // room/wing resolved from node_names map, not drawer fields.
    // Give each drawer a distinct parent_node_id so they map to different rooms.
    let mut k = base_drawer("k");
    k.parent_node_id = "parent-k".to_string();
    let mut s = base_drawer("s");
    s.parent_node_id = "parent-s".to_string();
    let mut node_names = BTreeMap::new();
    node_names.insert("parent-k".to_string(), ("wing".to_string(), "kitchen".to_string()));
    node_names.insert("parent-s".to_string(), ("wing".to_string(), "study".to_string()));
    let frame = make_frame(vec![Filter::InRoom("kitchen".to_string())]);
    let result =
        BitmapEvaluator::evaluate(&frame, &[k.clone(), s.clone()], store.as_ref(), &node_names).unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].id, "k");
}

#[test]
fn lineage_id_filter() {
    let store = make_store();
    let target = Uuid::new_v4();
    let mut a = base_drawer("a");
    a.lineage_id = target;
    let b = base_drawer("b");
    let frame = make_frame(vec![Filter::LineageID(target)]);
    let result = BitmapEvaluator::evaluate(&frame, &[a, b], store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].id, "a");
}

#[test]
fn event_after_and_before_inclusive() {
    let store = make_store();
    let mut early = base_drawer("early");
    early.event_time = NOW + 1;
    let mut edge = base_drawer("edge");
    edge.event_time = NOW + 50;
    let mut late = base_drawer("late");
    late.event_time = NOW + 100;
    // [NOW+10, NOW+50] — the edge drawer sits exactly on the upper
    // bound and must be INSIDE (inclusive window semantics, unlike
    // the strict created* pair).
    let frame = make_frame(vec![Filter::All(vec![
        Filter::EventAfter(NOW + 10),
        Filter::EventBefore(NOW + 50),
    ])]);
    let result = BitmapEvaluator::evaluate(
        &frame, &[early, edge, late], store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].id, "edge");
}

#[test]
fn created_after_and_before() {
    let store = make_store();
    let mut early = base_drawer("early");
    early.filed_at = NOW + 1;
    let mut late = base_drawer("late");
    late.filed_at = NOW + 100;
    let frame = make_frame(vec![Filter::CreatedAfter(NOW + 50)]);
    let result =
        BitmapEvaluator::evaluate(&frame, &[early.clone(), late.clone()], store.as_ref(), &BTreeMap::new())
            .unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].id, "late");
    let frame = make_frame(vec![Filter::CreatedBefore(NOW + 50)]);
    let result = BitmapEvaluator::evaluate(&frame, &[early, late], store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].id, "early");
}

#[test]
fn lattice_under_prefix_match() {
    let store = make_store();
    let mut child = base_drawer("c");
    child.udc_code = "547.12".to_string();
    let mut sibling = base_drawer("s");
    sibling.udc_code = "612.0".to_string();
    let frame = make_frame(vec![Filter::LatticeUnder("547".to_string())]);
    let result = BitmapEvaluator::evaluate(&frame, &[child, sibling], store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].id, "c");
}

#[test]
fn wikidata_concept_matches_primary_and_secondary_no_false_match() {
    let store = make_store();
    let mut primary = base_drawer("p");
    primary.wikidata_qid = Some("Q11351".to_string());
    let mut secondary = base_drawer("s");
    secondary.wikidata_qids_secondary = Some("Q11351,Q42".to_string());
    let mut q1_only = base_drawer("q1");
    // Caller must NOT see `Q1` for a query asking `Q11` — the
    // padded-comma test prevents that false match.
    q1_only.wikidata_qid = Some("Q1".to_string());
    let frame = make_frame(vec![Filter::WikidataConcept("Q11351".to_string())]);
    let result =
        BitmapEvaluator::evaluate(&frame, &[primary, secondary, q1_only], store.as_ref(), &BTreeMap::new())
            .unwrap();
    assert_eq!(result.len(), 2);
}
