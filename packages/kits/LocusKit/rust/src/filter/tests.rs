// codechi:test zit
use super::*;

#[test]
fn recall_frame_defaults_match_swift_shape() {
    let frame = RecallFrame::new(vec![Filter::CurrentlyBelieve]);
    assert_eq!(frame.hydration_level, HydrationLevel::Structured);
    assert_eq!(frame.ordering, Ordering::ByEventTimeDesc);
    assert_eq!(frame.limit, None);
    assert_eq!(frame.as_of, None);
}

#[test]
fn filter_composition_is_recursive() {
    let f = Filter::All(vec![
        Filter::Trustworthy,
        Filter::Not(Box::new(Filter::Unconfirmed)),
        Filter::Any(vec![
            Filter::InRoom("kitchen".to_string()),
            Filter::InRoom("study".to_string()),
        ]),
    ]);
    // Shape check: cloning preserves equality.
    assert_eq!(f.clone(), f);
}

#[test]
fn state_cluster_cases_distinct() {
    assert_ne!(StateCluster::KnowNow, StateCluster::KnewPast);
    assert_ne!(StateCluster::KnewPast, StateCluster::Terminal);
}
