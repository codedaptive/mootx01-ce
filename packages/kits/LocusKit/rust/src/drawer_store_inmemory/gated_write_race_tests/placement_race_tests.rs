// codechi:test rit
//! Pins the Rust-only refusal "reanchor source changed while its placement was resolved":
//! a peer's parent change racing a reanchor's placement (LOCUSKIT_SPEC § 5, gated-read paragraph).
use super::*;

#[test]
fn a_source_change_racing_reanchor_placement_is_refused() {
    let (inner, racing, store, id) = raced_drawer(State::Active);
    crate::node_store::NodeStore::new(inner.clone(), None).create_root("Estate", NOW).unwrap();
    let raced_parent = Uuid::new_v4().to_string();
    *racing.race.lock().unwrap() = Some((id.clone(), BTreeMap::from([(
        "parent_node_id".to_string(), TypedValue::Text(raced_parent.clone()))])));
    let audit_before = store.audit_events_for_row(&id).unwrap().len();

    match store.reanchor_gated(&id, Some("new-room"), Some("new-wing"), None, "alice", None, NOW + 1) {
        Err(LocusKitError::InvalidContent(detail)) => assert_eq!(
            detail, "reanchor source changed while its placement was resolved"
        ),
        other => panic!("the reanchor of a changed source went through: {other:?}"),
    }
    assert!(racing.race.lock().unwrap().is_none(), "the race was applied");
    assert_eq!(string_value_of(stored_row(inner.as_ref(), &id).get("parent_node_id")), raced_parent);
    assert_eq!(store.audit_events_for_row(&id).unwrap().len(), audit_before, "no audit row written");
}
