use std::sync::Arc;

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::estate_verbs::CHEST_REBIN_VERB;
use locus_kit::error::LocusKitError;
use locus_kit::frames::CaptureFrame;
use substrate_lib::verbs::RowId;
use substrate_types::hlc::HLCGenerator;
use uuid::Uuid;

use crate::regrade_clock_fixture::NOW;
use crate::scratch::ScratchDir;

#[test]
fn chest_rebin_stamps_from_estate_clock() {
    let scratch = ScratchDir::new("rebin-audit-clock");
    let store = Arc::new(SqliteDrawerStore::from_path(&scratch.file("estate.sqlite"), NOW, None, 5.0).unwrap());
    let estate = Estate::create(store.clone() as Arc<dyn DrawerStore>, OwnerCredentials::new("test-owner"), None).unwrap();
    let mut room_node_id = String::new();
    for content in ["first note", "second note", "third note"] {
        let mut frame = CaptureFrame::new(content, CaptureChannel::Typed, "Desk", LatticeAnchor::udc("004"), "test-agent", "test-v1");
        frame.wing = Some("Study".into());
        let drawer = estate.capture(frame, NOW).unwrap();
        room_node_id = drawer.parent_node_id;
    }
    let before = store.audit_events(None, 100).unwrap();
    let d1 = store.draw_audit_stamp(4_000_000_000_000).unwrap();
    estate.rebin_room("Study", "Desk", NOW).unwrap();
    let d2 = store.draw_audit_stamp(d1.physical_time + 1).unwrap();
    let after = store.audit_events(None, 100).unwrap();
    let rebin: Vec<_> = after.iter()
        .filter(|event| event.verb == CHEST_REBIN_VERB && !before.iter().any(|old| old.event_id == event.event_id))
        .collect();

    assert_eq!(rebin.len(), 1, "one new chestRebin event");
    let event = rebin[0];
    assert_eq!(event.row_id, RowId(Uuid::parse_str(&room_node_id).unwrap().as_u128()));
    assert_eq!(event.hlc.node_id, d1.node_id, "rebin audit stamp node");
    assert!(d1 < event.hlc && event.hlc < d2, "rebin stamp {:?} not between {:?} and {:?}", event.hlc, d1, d2);
}

#[test]
fn chest_rebin_refuses_on_exhausted_estate_clock() {
    let scratch = ScratchDir::new("rebin-exhausted-estate-clock");
    let path = scratch.file("estate.sqlite");
    let store = Arc::new(SqliteDrawerStore::from_path(&path, NOW, None, 5.0).unwrap());
    let estate = Estate::create(store.clone() as Arc<dyn DrawerStore>, OwnerCredentials::new("test-owner"), None).unwrap();
    let mut ids = Vec::new();
    for content in ["first note", "second note", "third note"] {
        let mut frame = CaptureFrame::new(content, CaptureChannel::Typed, "Desk", LatticeAnchor::udc("004"), "test-agent", "test-v1");
        frame.wing = Some("Study".into());
        ids.push(estate.capture(frame, NOW).unwrap().id);
    }
    let _exhausted = SqliteDrawerStore::from_path(
        &path, NOW, Some(HLCGenerator::with_state(1, i64::MAX, i32::MAX)), 5.0,
    ).unwrap();
    assert!(matches!(store.draw_audit_stamp(NOW), Err(LocusKitError::HlcCounterExhausted)));
    let parents: Vec<_> = ids.iter().map(|id| store.get_drawer(id).unwrap().unwrap().parent_node_id).collect();
    let chests = estate.chests_in("Study", "Desk").unwrap();
    let events = store.audit_events(None, 100).unwrap();
    assert_eq!(parents.len(), 3);
    assert!(chests.is_empty());

    assert!(matches!(estate.rebin_room("Study", "Desk", NOW), Err(LocusKitError::HlcCounterExhausted)));

    let after_parents: Vec<_> = ids.iter().map(|id| store.get_drawer(id).unwrap().unwrap().parent_node_id).collect();
    assert_eq!(after_parents, parents);
    assert!(estate.chests_in("Study", "Desk").unwrap().is_empty());
    let after_events = store.audit_events(None, 100).unwrap();
    assert_eq!(after_events.len(), events.len());
}
