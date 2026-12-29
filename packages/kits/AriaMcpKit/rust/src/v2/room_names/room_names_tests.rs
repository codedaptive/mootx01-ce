// codechi:test rit
//! Tests of the room-name fill: the pure rule, and the fill against an estate.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::Arc;

use cognition_kit::PreciseMatch;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::Filter;
use locus_kit::frames::CaptureFrame;
use uuid::Uuid;

use super::{distinct_parent_ids, fill_match_rooms, fill_match_rooms_with};

// Epoch milliseconds: the Drawer capture and PreciseMatch instant clock.
const NOW: i64 = 1_700_000_000_000;

fn row(id: &str, room: &str) -> PreciseMatch {
    PreciseMatch {
        id: id.to_owned(),
        room: room.to_owned(),
        content: format!("content of {id}"),
        score: 0.5,
        event_time: Some(NOW),
        span_hit: None,
    }
}

fn parents(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs.iter().map(|(id, parent)| ((*id).to_owned(), (*parent).to_owned())).collect()
}

fn rooms(matches: &[PreciseMatch]) -> Vec<(String, String)> {
    matches.iter().map(|m| (m.id.clone(), m.room.clone())).collect()
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(id, room)| ((*id).to_owned(), (*room).to_owned())).collect()
}

// Pairs parentNodeIDsCleansAndSorts: empty ids drop out, duplicates collapse, the result is sorted.
#[test]
fn parent_node_ids_cleans_and_sorts() {
    let got = distinct_parent_ids(["", "b", "a", "b"]);
    assert_eq!(got, vec!["a".to_string(), "b".to_string()]);
}

// Pairs resolverGetsCleanedIDs: the resolver runs once with the distinct non-empty parents, and each
// row takes the name of its own parent or stays "".
#[test]
fn resolver_gets_cleaned_ids() {
    let mut matches = vec![row("m1", ""), row("m2", ""), row("m3", ""), row("m4", ""), row("m5", "stale")];
    let known = parents(&[("m1", "n1"), ("m2", ""), ("m4", "n1"), ("m5", "n9")]);
    let calls: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());

    fill_match_rooms_with(&mut matches, &known, |ids| {
        calls.borrow_mut().push(ids.to_vec());
        Ok::<_, &'static str>(HashMap::from([("n1".to_string(), ("W".to_string(), "Kitchen".to_string()))]))
    }).expect("resolve names");

    assert_eq!(
        *calls.borrow(),
        vec![vec!["n1".to_string(), "n9".to_string()]],
        "the resolver must run exactly once, with the distinct non-empty parents [n1, n9]",
    );
    assert_eq!(
        rooms(&matches),
        pairs(&[("m1", "Kitchen"), ("m2", ""), ("m3", ""), ("m4", "Kitchen"), ("m5", "")]),
        "m1 and m4 take n1's name; m2 has no parent, m3 is absent from parents, m5's parent is unknown to the resolver",
    );
}

#[test]
fn resolver_error_propagates() {
    let mut matches = vec![row("m1", ""), row("missing", "")];
    let known = parents(&[("m1", "n1")]);
    let calls: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
    let result = fill_match_rooms_with(&mut matches, &known, |ids| {
        calls.borrow_mut().push(ids.to_vec());
        Err::<HashMap<String, (String, String)>, _>("node read failed")
    });
    assert_eq!(result, Err("node read failed"));
    assert_eq!(*calls.borrow(), vec![vec!["n1".to_string()]]);
}

#[test]
fn fill_match_rooms_on_a_never_opened_handle_is_estate_not_open() {
    let coordinator = EstateCoordinator::new();
    let handle = EstateHandle::new([9; 16], 0, 0).unwrap();
    let mut matches = vec![row("m1", "")];
    let result = fill_match_rooms(
        &coordinator, &handle, &Filter::SensitivityAtMost(AdjectiveSensitivity::Normal), &mut matches,
    );
    assert!(matches!(result, Err(genius_locus_kit::coordinator::VerbDispatchError::EstateNotOpen { .. })));
}

// Pairs noIDsSkipsResolver: with no non-empty parent, the resolver never runs and every room is
// cleared; with no matches, the resolver never runs.
#[test]
fn no_ids_skips_resolver() {
    let calls = Cell::new(0usize);

    let mut matches = vec![row("m1", "stale"), row("m2", "stale")];
    fill_match_rooms_with(&mut matches, &parents(&[("m1", "")]), |_| {
        calls.set(calls.get() + 1);
        Ok::<_, &'static str>(HashMap::new())
    }).expect("resolve names");
    assert_eq!(calls.get(), 0, "the resolver must not run when every parent is empty or absent");
    assert_eq!(
        rooms(&matches),
        pairs(&[("m1", ""), ("m2", "")]),
        "a row with no resolvable parent must be cleared to the empty room",
    );

    let mut none: Vec<PreciseMatch> = Vec::new();
    fill_match_rooms_with(&mut none, &parents(&[("x", "n1")]), |_| {
        calls.set(calls.get() + 1);
        Ok::<_, &'static str>(HashMap::new())
    }).expect("resolve names");
    assert_eq!(calls.get(), 0, "the resolver must not run when there are no matches");
    assert!(none.is_empty());
}

// No Swift twin (the Swift resolver is injected): against a real in-memory estate, a drawer filed into room "Kitchen"
// takes that display name, and an unknown id keeps "" in its position.
#[test]
fn fill_match_rooms_names_a_filed_drawer_and_leaves_an_unknown_match_empty() {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(Arc::clone(&store), OwnerCredentials::new("owner"), 0, 100)
        .expect("open the in-memory estate");

    let mut frame = CaptureFrame::new(
        "the kettle was descaled on sunday",
        CaptureChannel::Typed,
        "Kitchen",
        LatticeAnchor::udc("0"),
        "room-names-tests",
        "test-embed-v1",
    );
    frame.wing = Some("W".to_string());
    let drawer = coord.capture(&handle, frame, NOW).expect("file the drawer into room Kitchen");

    // Fixture check: the drawer's room must resolve through the coordinator,
    // so a failure below is about the fill, not the setup.
    let named = coord
        .try_resolve_drawer_node_names(&handle, &[drawer.parent_node_id.clone()])
        .expect("fixture: resolve the filed drawer's parent node");
    assert_eq!(
        named.get(&drawer.parent_node_id),
        Some(&("W".to_string(), "Kitchen".to_string())),
        "fixture: the filed drawer's parent node must resolve to (W, Kitchen)",
    );

    let unknown = Uuid::from_u128(0x9001).to_string();
    let mut matches = vec![row(&drawer.id, ""), row(&unknown, "")];
    let filter = Filter::SensitivityAtMost(AdjectiveSensitivity::Normal);

    fill_match_rooms(&coord, &handle, &filter, &mut matches).expect("fill rooms");

    assert_eq!(matches.len(), 2, "the fill must not add or drop rows");
    assert_eq!(matches[0].id, drawer.id, "row order must be kept");
    assert_eq!(matches[0].room, "Kitchen", "the filed drawer's row must carry its room display name");
    assert_eq!(matches[1].id, unknown, "the unknown row must stay in place");
    assert_eq!(matches[1].room, "", "an unknown drawer id must keep an empty room");
}
