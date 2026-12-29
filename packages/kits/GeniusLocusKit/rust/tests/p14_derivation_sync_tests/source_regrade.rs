// codechi:test rit
// Source re-grades: a producer's re-grade after acceptance reaches the
// receiver's facts, and a receiver's trust re-grade before arrival still accepts.

use std::time::{SystemTime, UNIX_EPOCH};

use convergence_kit::{SyncEngine, SyncEventKind, SyncRecord};
use convergence_kit::record::SyncValueMap;
use genius_locus_kit::derivations::DerivationDisposition;
use locus_kit::{adjectives::AdjectiveSensitivity, drawer_store::DrawerStore};
use persistence_kit::TypedValue;
use substrate_types::hlc::HLC;
use uuid::Uuid;

use crate::p14_derivation_sync_support::*;

use super::support::respell_source;

/// A source re-grade on the producer after the receiver accepted its facts:
/// the drawer row travels through the
/// federation engine, and LocusKit's inbound seam re-derives the receiver's
/// own copies of the facts with the receiver's own audit events. Swift twin:
/// `P14DerivationSyncTests.regradeAfterAcceptanceReachesTheReceiver`.
#[test]
fn a_source_regraded_on_the_producer_after_acceptance_reaches_the_receivers_facts_through_the_engine() {
    use locus_kit::frames::MutationKind;
    let (mut a, mut b, source_id, result_id, policies) = produced();
    let mut sequence = 0;
    send_all(&mut a, &mut b, &mut sequence);
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies, NOW).unwrap(),
        DerivationDisposition::Accepted);
    let ids: Vec<String> = visible(&b, &source_id).into_iter().map(|fact| fact.id).collect();
    assert!(!ids.is_empty());
    a.coordinator.mutate_at(&a.handle, &source_id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Elevated), None, NOW).unwrap();
    let drawer = rows(&a, "drawers").into_iter()
        .find(|row| row.get("id") == Some(&TypedValue::Text(source_id.clone()))).unwrap();
    // The producer's own re-grade also queued its fact rows (which the
    // receiver drops: kg_facts sync append-only), so the counts of
    // `send_rows_at` do not hold here; the drawer is stamped one second ahead
    // of the wall clock rather than at SENT_AT.
    let key = Uuid::parse_str(&source_id).unwrap();
    sequence += 1;
    let millis = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64 + 1_000;
    a.engine.enqueue(SyncRecord::new("drawers", SyncEventKind::Insert, key, Some(SyncValueMap::from_typed(drawer.values)),
        HLC { physical_time: millis, logical_count: sequence as i32, node_id: 14 }, manifest().schema_version, KIT)).unwrap();
    a.engine.push().unwrap();
    b.engine.pull().unwrap();
    let source = b.store.get_drawer(&source_id).unwrap().unwrap();
    assert_eq!(source.adjective_bitmap >> 6 & 63, AdjectiveSensitivity::Elevated.raw_value(), "the re-grade applied");
    let access = locus_kit::fact_source_regrade::ACCESS_MASK;
    for id in ids {
        let fact = b.store.all_kg_facts().unwrap().into_iter().find(|fact| fact.id == id).unwrap();
        assert_eq!(fact.adjective_bitmap & access, source.adjective_bitmap & access, "{id}: the receiver's copy follows");
        let key = persistence_kit::row_key_derivation::deterministic_row_key(&id);
        let events: Vec<_> = b.storage.audit_log().events_for_row(key).unwrap().into_iter()
            .filter(|event| event.verb == locus_kit::fact_source_regrade::VERB).collect();
        assert_eq!(events.len(), 1, "{id}: one receiver event");
        assert_eq!(events[0].actor, locus_kit::fact_source_regrade::INBOUND_ACTOR);
    }
}

/// A trust re-grade on the receiver before the producer's result arrives:
/// the facts arrive under the receiver's held trust (the arrival rule), which
/// differs from the
/// artifact's, and the receiver still accepts the result, comparing the access
/// fields against the held source. Swift twin:
/// `P14DerivationSyncTests.receiverRegradeBeforeArrivalStillAccepts`.
#[test]
fn a_receiver_trust_regrade_before_the_result_arrives_still_accepts_with_the_held_trust() {
    use locus_kit::adjectives::Trust;
    use locus_kit::frames::MutationKind;
    // The held source is then re-filed in the other spelling of its id;
    // the source lookups and the access comparison still find it (LOCUSKIT_SPEC § ID binding).
    for respelled in [false, true] {
        let (mut a, mut b, source_id, result_id, policies) = produced();
        let mut sequence = 0;
        for table in ["nodes", "drawers"] { send(&mut a, &mut b, table, &mut sequence); }
        b.coordinator.mutate_at(&b.handle, &source_id, MutationKind::CorrectTrust(Trust::Derived), None, NOW).unwrap();
        for table in ["derivation_results", "derivation_result_parts", "kg_facts", "fact_derivation_bindings",
            "kg_fact_canonical_values"] { send(&mut a, &mut b, table, &mut sequence); }
        if respelled { respell_source(&b, &source_id); }
        assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies, NOW).unwrap(),
            DerivationDisposition::Accepted, "respelled {respelled}");
        let facts = visible(&b, &source_id);
        assert!(!facts.is_empty());
        for fact in facts {
            assert_eq!(fact.adjective_bitmap >> 18 & 63, Trust::Derived.raw_value(), "{}: the held trust", fact.id);
        }
    }
}
