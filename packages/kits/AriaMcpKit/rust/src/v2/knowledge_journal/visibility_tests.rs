// codechi:test rit
//! The gates the projection applies, one predicate at a time. The
//! adjective bitmap packs state (bits 0-5), sensitivity (6-11) and
//! exportability (12-17).

use locus_kit::{adjectives::{AdjectiveSensitivity, State}, tunnel_operational::{TunnelKind, TunnelLifecycle}};

use super::coordinator_lower_support::windowed_canonical_query;
use super::state_name::state_name;
use super::test_support::{admission, adjectives, drawer, edge, fact, PUBLIC};
use super::{V2FactSearchRequest, V2KnowledgeJournalError};

#[test]
fn fact_gate_is_ceiling_and_exportability() {
    let private = fact(adjectives(State::Active, AdjectiveSensitivity::Normal, 0));
    let public = fact(adjectives(State::Active, AdjectiveSensitivity::Normal, PUBLIC));
    let restricted = fact(adjectives(State::Active, AdjectiveSensitivity::Restricted, PUBLIC));
    assert!(admission(false).fact_admitted(&private));
    assert!(!admission(true).fact_admitted(&private));
    assert!(admission(true).fact_admitted(&public));
    assert!(!admission(false).fact_admitted(&restricted));
}

#[test]
fn source_gate_hides_tombstoned_restricted_and_private_under_exportable_only() {
    let public = drawer(adjectives(State::Superseded, AdjectiveSensitivity::Normal, PUBLIC));
    assert!(admission(true).source_visible(&public));
    let mut stamped = public.clone();
    stamped.tombstoned_at = Some(1);
    assert!(!admission(false).source_visible(&stamped));
    // Tombstoned by state alone, with no tombstone timestamp.
    let by_state = drawer(adjectives(State::Tombstoned, AdjectiveSensitivity::Normal, PUBLIC));
    assert!(by_state.tombstoned_at.is_none());
    assert!(!admission(false).source_visible(&by_state));
    let restricted = drawer(adjectives(State::Active, AdjectiveSensitivity::Restricted, PUBLIC));
    assert!(!admission(false).source_visible(&restricted));
    let private = drawer(adjectives(State::Active, AdjectiveSensitivity::Normal, 0));
    assert!(admission(false).source_visible(&private));
    assert!(!admission(true).source_visible(&private));
}

#[test]
fn successor_edge_gate_is_settled_supersedes_under_ceiling_and_exportable() {
    let public = adjectives(State::Active, AdjectiveSensitivity::Normal, PUBLIC);
    assert!(admission(true).successor_edge_admitted(&edge(TunnelKind::Supersedes, public)));
    let private = adjectives(State::Active, AdjectiveSensitivity::Normal, 0);
    assert!(admission(false).successor_edge_admitted(&edge(TunnelKind::Supersedes, private)));
    assert!(!admission(true).successor_edge_admitted(&edge(TunnelKind::Supersedes, private)));
    assert!(!admission(false).successor_edge_admitted(&edge(TunnelKind::References, public)));
    let restricted = adjectives(State::Active, AdjectiveSensitivity::Restricted, PUBLIC);
    assert!(!admission(false).successor_edge_admitted(&edge(TunnelKind::Supersedes, restricted)));
    let proposed = edge(TunnelKind::Supersedes, public).with_lifecycle(TunnelLifecycle::Proposed);
    assert!(!admission(false).successor_edge_admitted(&proposed));
}

/// A canonical fact query carries the call's start_date / end_date window
/// (inclusive epoch milliseconds; a date-only end covers its whole UTC
/// day), no window leaves it open, and a malformed bound is refused as
/// invalid_argument.
#[test]
fn a_canonical_query_carries_the_call_window() {
    let base = V2FactSearchRequest::decode(&serving_lib::JsonValue::Object(std::collections::BTreeMap::from([
        ("source_states".to_owned(), serving_lib::JsonValue::Array(vec![serving_lib::JsonValue::String("current".to_owned())])),
    ]))).unwrap().canonical_query.unwrap();
    let _call = super::super::event_window::CallGuard::new();
    let open = windowed_canonical_query(base.clone()).unwrap();
    assert_eq!((open.event_after, open.event_before), (None, None));
    super::super::event_window::configure(Some(serving_lib::JsonValue::String("2022-01-01".into())),
        Some(serving_lib::JsonValue::String("2024-06-01".into())));
    let windowed = windowed_canonical_query(base.clone()).unwrap();
    assert_eq!(windowed.event_after, Some(1_640_995_200_000));
    assert_eq!(windowed.event_before, Some(1_717_286_399_999));
    super::super::event_window::configure(Some(serving_lib::JsonValue::String("June 2024".into())), None);
    assert!(matches!(windowed_canonical_query(base).unwrap_err(),
        V2KnowledgeJournalError::InvalidArgument { ref code, ref path, .. } if code == "invalid_argument" && path == "start_date"));
}

#[test]
fn state_names_are_swift_case_names() {
    assert_eq!(state_name(State::Active), "active");
    assert_eq!(state_name(State::Superseded), "superseded");
    assert_eq!(state_name(State::Withdrawn), "withdrawn");
    assert_eq!(state_name(State::Tombstoned), "tombstoned");
}
