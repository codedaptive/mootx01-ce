// codechi:test rit
// Facts contested on the receiver by a peer's tightening, before and after
// their result was accepted.

use std::time::{SystemTime, UNIX_EPOCH};

use convergence_kit::{SyncEngine, SyncEventKind, SyncRecord};
use convergence_kit::record::SyncValueMap;
use genius_locus_kit::derivations::DerivationDisposition;
use persistence_kit::TypedValue;
use substrate_types::hlc::HLC;
use uuid::Uuid;

use crate::p14_derivation_sync_support::*;

/// The producer's source row as a concurrent peer's correction left it: active
/// again and raised to elevated, stamped one second ahead of the wall clock so
/// it wins over SENT_AT when that stamp is later than NOW. A local correction
/// of an accepted drawer is refused by the
/// gate, so this is how a tightening meets accepted facts. Swift twin:
/// `tightenedPeerRow`.
fn send_tightened_peer_drawer(a: &mut Peer, b: &mut Peer, source_id: &str, sequence: &mut i64) {
    let mut drawer = rows(a, "drawers").into_iter()
        .find(|row| row.get("id") == Some(&TypedValue::Text(source_id.to_string()))).unwrap();
    let adjective = match drawer.get("adjectiveBitmap") { Some(TypedValue::Bitmap(v)) | Some(TypedValue::Int(v)) => *v, _ => 0 };
    // State bits 0-5 to active (0); sensitivity bits 6-11 to elevated (16).
    drawer.values.insert("adjectiveBitmap".into(), TypedValue::Bitmap((adjective & !(63 << 6) & !63) | (16 << 6)));
    let key = Uuid::parse_str(source_id).unwrap();
    *sequence += 1;
    let millis = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64 + 1_000;
    a.engine.enqueue(SyncRecord::new("drawers", SyncEventKind::Insert, key, Some(SyncValueMap::from_typed(drawer.values)),
        HLC { physical_time: millis, logical_count: *sequence as i32, node_id: 14 }, manifest().schema_version, KIT)).unwrap();
    a.engine.push().unwrap();
    b.engine.pull().unwrap();
}

/// The receiver's stored copies of the source's facts: (id, adjective bitmap).
fn stored_facts(peer: &Peer, source_id: &str) -> Vec<(String, i64)> {
    rows(peer, "kg_facts").into_iter()
        .filter(|row| row.get("sourceDrawerID") == Some(&TypedValue::Text(source_id.to_string())))
        .map(|row| {
            let id = match row.get("id") { Some(TypedValue::Text(id)) => id.clone(), _ => String::new() };
            let adjective = match row.get("adjectiveBitmap") { Some(TypedValue::Bitmap(v)) | Some(TypedValue::Int(v)) => *v, _ => 0 };
            (id, adjective)
        })
        .collect()
}

/// Facts filed accepted with their source and contested on the receiver by a
/// peer's tightening before acceptance: the result is still
/// accepted, because a contested copy of an accepted artifact fact agrees.
/// Swift twin: `demotedBeforeAcceptanceStillAccepts`.
#[test]
fn facts_contested_on_the_receiver_before_acceptance_still_accept_their_result() {
    let (mut a, mut b, source_id, result_id, policies) = produced_kind("accepted", None);
    let mut sequence = 0;
    send_all(&mut a, &mut b, &mut sequence);
    let filed = stored_facts(&b, &source_id);
    assert!(!filed.is_empty());
    for (id, adjective) in &filed { assert_eq!(adjective & 63, 3, "{id}: filed with its accepted source's state"); }
    send_tightened_peer_drawer(&mut a, &mut b, &source_id, &mut sequence);
    for (id, adjective) in stored_facts(&b, &source_id) {
        assert_eq!(adjective & 63, 2, "{id}: contested by the tightening");
        assert_eq!(adjective >> 6 & 63, 16, "{id}: elevated");
        let key = persistence_kit::row_key_derivation::deterministic_row_key(&id);
        let events = b.storage.audit_log().events_for_row(key).unwrap();
        let count = |verb: &str| events.iter().filter(|event| event.verb == verb
            && event.actor == locus_kit::fact_source_regrade::INBOUND_ACTOR).count();
        assert_eq!(count(locus_kit::fact_source_regrade::DEMOTION_VERB), 1, "{id}");
        assert_eq!(count(locus_kit::fact_source_regrade::VERB), 1, "{id}");
    }
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies, NOW).unwrap(),
        DerivationDisposition::Accepted, "a contested copy of an accepted artifact fact agrees");
}

/// A fact contested on the receiver after its result was accepted: the
/// acceptance cursor's next lap retains the result. Swift twin:
/// `demotedAfterAcceptanceIsRetained`.
#[test]
fn a_fact_contested_after_its_result_was_accepted_is_retained_on_the_next_lap() {
    let (mut a, mut b, source_id, result_id, policies) = produced_kind("accepted", None);
    let mut sequence = 0;
    send_all(&mut a, &mut b, &mut sequence);
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies, NOW).unwrap(),
        DerivationDisposition::Accepted);
    send_tightened_peer_drawer(&mut a, &mut b, &source_id, &mut sequence);
    let facts = stored_facts(&b, &source_id);
    assert!(!facts.is_empty());
    for (id, adjective) in facts { assert_eq!(adjective & 63, 2, "{id}"); }
    let report = b.coordinator.reconcile_derived_artifacts(&b.handle, 64, NOW, &policies).unwrap();
    assert!(report.retained >= 1, "the accepted result is retained");
    assert_eq!((report.refused, report.stale, report.invalid), (0, 0, 0));
}
