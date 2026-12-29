// codechi:test rit
//! The accepted-fact demotion goes through the write gate.
//!
//! The demotion goes through the write gate (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts)

use std::collections::BTreeMap;

use locus_kit::adjectives::{AdjectiveSensitivity, Trust};
use locus_kit::fact_source_regrade::{recording_floor, DEMOTION_VERB, INBOUND_ACTOR, VERB};
use locus_kit::frames::MutationKind;
use locus_kit::inbound_sync::InboundSyncStorage;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;
use substrate_types::row_state::RowVerb;
use substrate_types::RowState;
use uuid::Uuid;

use super::support::{
    ACCEPTED, ACCESS, CONTESTED_RAW, MUTATE_NOW, add_accepted, bits, demotion_events, fixture, record,
    regrade_events, row, source_anchor,
};

#[test]
fn a_held_facts_demotion_is_admitted_by_the_gate_and_writes_the_event_the_direct_writer_wrote() {
    use locus_kit::fact_source_regrade::{backfill_lax, demotion_reason};
    let f = fixture();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap();
    let prior = add_accepted(&f, ACCEPTED);
    let before = row(&f.storage, "kg_facts", ACCEPTED);
    let prior_source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Restricted), None, MUTATE_NOW).unwrap();
    let source = row(&f.storage, "drawers", &f.source.id);
    let stored = row(&f.storage, "kg_facts", ACCEPTED);
    let demotion = demotion_events(&f, ACCEPTED);
    let regrade = regrade_events(&f, ACCEPTED);
    assert!(demotion.len() == 1 && regrade.len() == 1);
    let (event, next) = (&demotion[0], &regrade[0]);
    let provenance = bits(&before, "provenanceBitmap");
    let floored = bits(&stored, "operationalBitmap");
    // The floor the demotion records is the accepted access, per field
    // (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor, Demoted).
    assert_eq!(KGFact::access_floor_of(floored), Some(prior & ACCESS));
    assert_ne!(floored & KGFact::ACCESS_FLOOR_PER_FIELD_FLAG, 0);
    assert_eq!(floored & !KGFact::ACCESS_FLOOR_MASK, bits(&before, "operationalBitmap") & !KGFact::ACCESS_FLOOR_MASK);
    let contested = (prior & !63) | CONTESTED_RAW;
    assert_eq!(event.verb, "contestFromSourceRegrade");
    assert_eq!(event.before_bitmaps, Some((prior, bits(&before, "operationalBitmap"), provenance)));
    assert_eq!(event.after_bitmaps, (contested, floored, provenance));
    let anchor = source_anchor(&source);
    assert_eq!((event.before_lattice_anchor, event.after_lattice_anchor), (Some(anchor), anchor));
    assert_eq!(event.actor, next.actor);
    assert_eq!(event.reason, Some(demotion_reason(&f.source.id, Some(prior_source), bits(&source, "adjectiveBitmap"))));
    let row_key = row_key_derivation::deterministic_row_key(ACCEPTED);
    assert_eq!(event.row_id.0, row_key.as_u128());
    // The id is the content id over the event's wire fields, as the direct
    // writer computed it, so the event bytes match the other port's.
    assert_eq!(event.event_id, substrate_lib::audit_gate::content_id(event.estate_uuid, event.row_id, &event.hlc,
        DEMOTION_VERB, event.after_bitmaps, anchor));
    assert!(event.hlc < next.hlc, "the demotion precedes the re-grade");
    assert_eq!(next.before_bitmaps.map(|b| (b.0, b.1)), Some((contested, floored)), "the re-grade starts where the demotion ends");
    // The floor repair finds the demotion by its name: with the floor recorded
    // whole (bit 36 clear, no per-field marker), it keeps the floor
    // whole and marks it, rather than re-deriving it against the source.
    f.storage.row_store().update("kg_facts",
        BTreeMap::from([("operationalBitmap".to_string(), TypedValue::Bitmap(floored & !KGFact::ACCESS_FLOOR_PER_FIELD_FLAG))]),
        &StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(ACCEPTED.into()))).unwrap();
    backfill_lax(f.storage.as_ref(), 1_800_000_000_000).unwrap();
    let repaired = bits(&row(&f.storage, "kg_facts", ACCEPTED), "operationalBitmap");
    assert_eq!(KGFact::access_floor_of(repaired), Some(locus_kit::fact_source_regrade::without_i22(prior & ACCESS)));
    assert_ne!(repaired & KGFact::ACCESS_FLOOR_PER_FIELD_FLAG, 0);
}

#[test]
fn an_arriving_accepted_facts_demotion_is_admitted_by_the_gate_and_writes_the_event_the_direct_writer_wrote() {
    use locus_kit::fact_source_regrade::demotion_reason;
    let f = fixture();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap();
    add_accepted(&f, ACCEPTED);
    let arriving = "00000000-0000-4000-8000-00000000f0c1";
    let mut sent = record(&f.storage, "kg_facts", ACCEPTED);
    sent.insert("id".into(), TypedValue::Text(arriving.into()));
    let sent_bits = bits(&sent, "adjectiveBitmap");
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Elevated), None, MUTATE_NOW).unwrap();
    InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock()).row_store().insert_sync("kg_facts", sent).unwrap();
    let source = row(&f.storage, "drawers", &f.source.id);
    let stored = row(&f.storage, "kg_facts", arriving);
    let demotion = demotion_events(&f, arriving);
    assert_eq!(demotion.len(), 1);
    let event = &demotion[0];
    let (adjective, operational, provenance) =
        (bits(&stored, "adjectiveBitmap"), bits(&stored, "operationalBitmap"), bits(&stored, "provenanceBitmap"));
    assert_eq!(event.verb, "contestFromSourceRegrade");
    assert_eq!(event.before_bitmaps, Some((sent_bits, operational, provenance)));
    assert_eq!(event.after_bitmaps, (adjective, operational, provenance));
    assert_eq!(adjective & 63, CONTESTED_RAW);
    let anchor = source_anchor(&source);
    assert_eq!((event.before_lattice_anchor, event.after_lattice_anchor), (Some(anchor), anchor));
    assert_eq!(event.actor, INBOUND_ACTOR);
    assert_eq!(event.reason, Some(demotion_reason(&f.source.id, None, 0)));
    assert_eq!(event.event_id, substrate_lib::audit_gate::content_id(event.estate_uuid, event.row_id, &event.hlc,
        DEMOTION_VERB, event.after_bitmaps, anchor));
}

#[test]
fn the_gated_demotion_refuses_what_the_gate_cannot_admit() {
    use locus_kit::fact_source_regrade::demotion_event;
    let accepted = RowState::Accepted as i64 | (Trust::Canonical.raw_value() << 18);
    let contested = (accepted & !63) | CONTESTED_RAW;
    let demote = |before: (i64, i64, i64), after: (i64, i64, i64)| demotion_event(Uuid::new_v4(), ACCEPTED,
        substrate_types::hlc::HLC::new(1, 0, 0), before, after, substrate_lib::verbs::LatticeAnchor::new(1, 0), "t",
        "r".to_string());
    // The gate registers this writer's name for Contest, the re-grade's name for
    // Mutate (SUBSTRATELIB_SPEC § 5.3), and no name for any other verb.
    assert_eq!(substrate_lib::audit_gate::recorded_event_names(RowVerb::Contest), &[DEMOTION_VERB]);
    assert_eq!(substrate_lib::audit_gate::recorded_event_names(RowVerb::Mutate), &[VERB]);
    for verb in [RowVerb::Capture, RowVerb::Observe, RowVerb::Retract, RowVerb::Promote, RowVerb::Reject,
        RowVerb::Supersede, RowVerb::Decay, RowVerb::Expire, RowVerb::ResolveContest, RowVerb::Tombstone] {
        assert!(substrate_lib::audit_gate::recorded_event_names(verb).is_empty(), "{verb:?} registers no name");
    }
    // Admitted: the state and the floor move, the reason and name are kept.
    let floored = recording_floor(0, accepted & ACCESS);
    let event = demote((accepted, 0, 7), (contested, floored, 7)).unwrap();
    assert_eq!((event.verb.as_str(), event.reason.as_deref()), (DEMOTION_VERB, Some("r")));
    assert_eq!((event.after_adjective, event.after_operational, event.after_provenance), (contested, floored, 7));
    // Tombstoned before: the table has no (tombstoned, contest) edge.
    let tombstoned = (accepted & !63) | RowState::Tombstoned as i64;
    assert!(matches!(demote((tombstoned, 0, 7), (contested, 0, 7)), Err(StorageError::ConstraintViolation { .. })));
    // Trust raw 9 is off the basis scale (0-6). The refusal names neither the
    // fact nor the value: on an arrival both come from the peer.
    match demote((accepted, 0, 7), ((contested & !(63 << 18)) | (9 << 18), 0, 7)) {
        Err(StorageError::ConstraintViolation { detail }) => {
            assert_eq!(detail, "an accepted kg_facts row cannot be demoted: the write gate refuses an illegal value for field trust");
            assert!(!detail.contains(ACCEPTED) && !detail.contains('9'));
        }
        other => panic!("expected a refusal, got {other:?}"),
    }
    // Provenance has no slot in the demotion vocabulary.
    assert!(matches!(demote((accepted, 0, 7), (contested, 0, 8)), Err(StorageError::ConstraintViolation { .. })));
    // Operational bits outside the floor slot are not written.
    assert!(matches!(demote((accepted, 0, 7), (contested, 1 << 15, 7)), Err(StorageError::ConstraintViolation { .. })));
}
