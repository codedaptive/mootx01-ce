// codechi:test zit
use super::super::*;
use super::support::*;

// -----------------------------------------------------------------
// Content tier
// -----------------------------------------------------------------

#[test]
fn content_matches_is_case_insensitive() {
    let store = make_store();
    let mut d = base_drawer("d");
    d.content = "Hello World".to_string();
    let frame = make_frame(vec![Filter::ContentMatches("WORLD".to_string())]);
    let result = BitmapEvaluator::evaluate(&frame, &[d], store.as_ref(), &BTreeMap::new()).unwrap();
    assert_eq!(result.len(), 1);
}
