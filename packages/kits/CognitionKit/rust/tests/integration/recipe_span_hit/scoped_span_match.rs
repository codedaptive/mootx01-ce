//! Scoped recall matches spans by drawer id through GLK's cue and question searches.

use cognition_kit::scoped_recall::run_scoped_recall;
use locus_kit::filter::Filter;

use super::support::{assert_target_span, Fixture, NOW, QUERY};

#[test]
fn scoped_matches_spans_by_id_through_glk_cue_and_question_search() {
    let fx = Fixture::new(false);
    let out = run_scoped_recall(&fx.coord, &fx.handle, QUERY, QUERY, "ops", Filter::Unconfirmed,
        10, 20, 10, 10, NOW + 2_000).expect("real scoped recipe");
    let target = out.iter().find(|m| m.id == fx.target.id).expect("scoped target");
    assert_eq!(target.source, "hit");
    assert_eq!(target.content, fx.target.content);
    assert_target_span(&target.span_hit, &fx.target.id, 2);
    let empty = out.iter().find(|m| m.id == fx.no_span.id).expect("spanless scoped control");
    assert!(empty.span_hit.is_none());
    assert!(!out.iter().any(|m| m.id == fx.walk.id), "unconnected non-cue drawer stays outside scope");
}
