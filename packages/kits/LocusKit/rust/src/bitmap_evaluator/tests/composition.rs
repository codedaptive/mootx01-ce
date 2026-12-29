// codechi:test zit
use super::super::*;
use super::support::*;

// -----------------------------------------------------------------
// Composition
// -----------------------------------------------------------------

#[test]
fn all_combinator_requires_every_child() {
    let store = make_store();
    let mut d = base_drawer("d");
    d.content = "pasta recipe".to_string();
    // room resolved from node_names map via parent_node_id.
    let mut node_names = BTreeMap::new();
    node_names.insert("test-parent".to_string(), ("wing".to_string(), "kitchen".to_string()));
    let frame = make_frame(vec![Filter::All(vec![
        Filter::InRoom("kitchen".to_string()),
        Filter::ContentMatches("pasta".to_string()),
    ])]);
    let result = BitmapEvaluator::evaluate(&frame, &[d], store.as_ref(), &node_names).unwrap();
    assert_eq!(result.len(), 1);
}

#[test]
fn any_combinator_short_circuits_on_first_match() {
    let store = make_store();
    let d = base_drawer("d");
    // room resolved from node_names map via parent_node_id.
    let mut node_names = BTreeMap::new();
    node_names.insert("test-parent".to_string(), ("wing".to_string(), "study".to_string()));
    let frame = make_frame(vec![Filter::Any(vec![
        Filter::InRoom("kitchen".to_string()),
        Filter::InRoom("study".to_string()),
    ])]);
    let result = BitmapEvaluator::evaluate(&frame, &[d], store.as_ref(), &node_names).unwrap();
    assert_eq!(result.len(), 1);
}

#[test]
fn not_combinator_inverts_bitmap_child() {
    // `Not` over a bitmap-tier filter inverts at the bitmap tier. Two rows: one
    // trustworthy (Observed), one not (Derived). The chain names a trust filter, so
    // the implicit `Trustworthy` default is not inserted, and `Not(Trustworthy)`
    // keeps only the row that is not trustworthy (`hi`, Derived).
    let store = make_store();
    let mut low = base_drawer("low");
    // Trust::Observed = 1 → trustworthy.
    low.adjective_bitmap = Trust::Observed.raw_value() << 18;
    let mut hi = base_drawer("hi");
    // Trust::Derived = 4 → not trustworthy.
    hi.adjective_bitmap = Trust::Derived.raw_value() << 18;
    let frame = make_frame(vec![Filter::Not(Box::new(Filter::Trustworthy))]);
    let result = BitmapEvaluator::evaluate(&frame, &[low, hi], store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].id, "hi");
}
