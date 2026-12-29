// codechi:test rit
use super::*;
use std::collections::HashSet;
use substrate_kernel::bit_field;
use crate::row_state::{self, BitmapFields, RowState, RowVerb};
use crate::verbs::{LatticeAnchor, NounType, RowId};
use substrate_types::hlc::HLC;
use super::audit_values::{AUDIT_EXPORTABILITY_VALUES, AUDIT_SENSITIVITY_VALUES, AUDIT_STATE_VALUES, AUDIT_TRUST_VALUES};

fn ch() -> FieldSlot { FieldSlot::with_values(Column::Operational, 0, 4, "captureChannel", &[0,1,2,3,4,5]) }
fn anchor() -> LatticeAnchor { LatticeAnchor::new(1, 0) }
fn hlc(p: i64) -> HLC { HLC::new(p, 0, 0) }
fn voc(u: Vec<FieldSlot>) -> Vocabulary { freeze(u).unwrap() }

#[test]
fn no_clobber() {
    let prior_adj = bit_field::write_field(3, 0, 18, 6) as u64; // trust=3
    let prior = BitmapFields { adjective: prior_adj, operational: 0xFF, provenance: 0 };
    let r = admit(1, RowId(2), NounType::Drawer, RowVerb::Mutate, Some(prior), Some(anchor()),
        &[FieldWrite { slot: ch(), value: 5 }], anchor(), &voc(vec![ch()]), hlc(1), "t", None, None);
    let ev = r.unwrap();
    assert_eq!((ev.after_bitmaps.0 >> 18) & 0x3F, 3);   // trust preserved
    assert_eq!(ev.after_bitmaps.1 & 0xF, 5);            // channel written
    assert_eq!((ev.after_bitmaps.1 >> 4) & 0xF, 0xF);   // neighbor preserved
}

#[test]
fn undeclared_field_rejected() {
    let bogus = FieldSlot::new(Column::Provenance, 0, 4, "undeclared");
    let r = admit(1, RowId(2), NounType::Drawer, RowVerb::Mutate, None, None,
        &[FieldWrite { slot: bogus, value: 1 }], anchor(), &voc(vec![ch()]), hlc(1), "t", None, None);
    assert!(matches!(r, Err(GateViolation::UndeclaredField(_))));
}

#[test]
fn illegal_value_rejected() {
    let r = admit(1, RowId(2), NounType::Drawer, RowVerb::Mutate, None, None,
        &[FieldWrite { slot: ch(), value: 7 }], anchor(), &voc(vec![ch()]), hlc(1), "t", None, None);
    assert!(matches!(r, Err(GateViolation::IllegalValue(_, 7))));
}

#[test]
fn over_width_value_rejected_not_truncated() {
    let wide = FieldSlot::new(Column::Operational, 0, 4, "wide");
    let r = admit(1, RowId(2), NounType::Drawer, RowVerb::Mutate, None, None,
        &[FieldWrite { slot: wide, value: 20 }], anchor(), &voc(vec![FieldSlot::new(Column::Operational,0,4,"wide")]), hlc(1), "t", None, None);
    assert!(matches!(r, Err(GateViolation::IllegalValue(_, 20))));
}

#[test]
fn illegal_transition_rejected() {
    let prior_adj = bit_field::write_field(RowState::Tombstoned as i64, 0, 0, 6) as u64;
    let prior = BitmapFields { adjective: prior_adj, operational: 0, provenance: 0 };
    let state_slot = FieldSlot::new(Column::Adjective, 0, 6, "state");
    let r = admit(1, RowId(2), NounType::Drawer, RowVerb::Mutate, Some(prior), Some(anchor()),
        &[FieldWrite { slot: state_slot, value: RowState::Active as i64 }], anchor(), &voc(vec![]), hlc(1), "t", None, None);
    assert!(matches!(r, Err(GateViolation::BasisViolation(_))));
}

/// Prior row whose adjective state raw is 7, which is not a `RowState`.
/// Sensitivity (0), exportability (0) and trust (canonical, 3) are declared,
/// so the state field is the only undeclared part of the row.
fn undeclared_state_prior() -> BitmapFields {
    BitmapFields { adjective: 7 | (3 << 18), operational: 0, provenance: 0 }
}

// An undeclared prior state raw is read as `Rejected`, so each verb below is
// judged from `Rejected`. The only edge out of `Rejected` is Tombstone.

#[test]
fn promote_from_undeclared_prior_state_is_refused_as_rejected() {
    // From Active, Promote would reach Accepted and admit this write. From
    // Rejected there is no Promote edge.
    let state_slot = FieldSlot::new(Column::Adjective, 0, 6, "state");
    let trust_slot = FieldSlot::new(Column::Adjective, 18, 6, "trust");
    let r = admit(1, RowId(2), NounType::Drawer, RowVerb::Promote, Some(undeclared_state_prior()), Some(anchor()),
        &[FieldWrite { slot: state_slot, value: RowState::Accepted as i64 },
          FieldWrite { slot: trust_slot, value: 3 }],
        anchor(), &voc(vec![]), hlc(1), "t", None, None);
    assert!(
        matches!(r, Err(GateViolation::BasisViolation(row_state::RowStateError::IllegalTransition(
            RowState::Rejected, RowVerb::Promote)))),
        "expected IllegalTransition(Rejected, Promote), got {r:?}"
    );
}

#[test]
fn mutate_from_undeclared_prior_state_is_refused_as_rejected() {
    // From Active, Mutate back to state 0 would be admitted. From Rejected
    // there is no Mutate edge.
    let state_slot = FieldSlot::new(Column::Adjective, 0, 6, "state");
    let r = admit(1, RowId(2), NounType::Drawer, RowVerb::Mutate, Some(undeclared_state_prior()), Some(anchor()),
        &[FieldWrite { slot: state_slot, value: RowState::Active as i64 }],
        anchor(), &voc(vec![]), hlc(1), "t", None, None);
    assert!(
        matches!(r, Err(GateViolation::BasisViolation(row_state::RowStateError::IllegalTransition(
            RowState::Rejected, RowVerb::Mutate)))),
        "expected IllegalTransition(Rejected, Mutate), got {r:?}"
    );
}

#[test]
fn tombstone_from_undeclared_prior_state_is_admitted() {
    // Control: Rejected --Tombstone--> Tombstoned is the one edge out of
    // Rejected, so the decoded prior admits this write.
    let state_slot = FieldSlot::new(Column::Adjective, 0, 6, "state");
    let ev = admit(1, RowId(2), NounType::Drawer, RowVerb::Tombstone, Some(undeclared_state_prior()), Some(anchor()),
        &[FieldWrite { slot: state_slot, value: RowState::Tombstoned as i64 }],
        anchor(), &voc(vec![]), hlc(1), "t", None, None)
        .expect("Rejected --Tombstone--> Tombstoned must be admitted");
    assert_eq!(ev.after_bitmaps.0 & 0x3F, RowState::Tombstoned as i64);
}

#[test]
fn content_id_deterministic() {
    let mk = || admit(1, RowId(2), NounType::Drawer, RowVerb::Capture, None, None,
        &[FieldWrite { slot: ch(), value: 2 }], anchor(), &voc(vec![ch()]), hlc(7), "t", None, None).unwrap().event_id;
    assert_eq!(mk(), mk());
}

/// The recorded event name and the reason:
/// the event records the name and reason given, the content id is over the
/// recorded name, and the state check still follows `verb`.
#[test]
fn event_name_and_reason_are_recorded() {
    let state_slot = FieldSlot::new(Column::Adjective, 0, 6, "state");
    let accepted = BitmapFields { adjective: RowState::Accepted as u64, operational: 0, provenance: 0 };
    let contest = |event: Option<&str>, reason: Option<String>| admit(1, RowId(2), NounType::KGFact,
        RowVerb::Contest, Some(accepted), Some(anchor()),
        &[FieldWrite { slot: state_slot.clone(), value: RowState::Contested as i64 }], anchor(), &voc(vec![]),
        hlc(3), "t", event, reason);
    let named = contest(Some("contestFromSourceRegrade"), Some("why".to_string())).unwrap();
    assert_eq!(named.verb, "contestFromSourceRegrade");
    assert_eq!(named.reason.as_deref(), Some("why"));
    assert_eq!(named.event_id, content_id(1, RowId(2), &hlc(3), "contestFromSourceRegrade",
        named.after_bitmaps, anchor()));
    // Defaults: the verb's own token, no reason, the id over that token.
    let plain = contest(None, None).unwrap();
    assert_eq!(plain.verb, "contest");
    assert_eq!(plain.reason, None);
    assert_eq!(plain.event_id, content_id(1, RowId(2), &hlc(3), "contest", plain.after_bitmaps, anchor()));
    assert_ne!(plain.event_id, named.event_id);
    // The reason is not part of the id.
    assert_eq!(contest(Some("contestFromSourceRegrade"), None).unwrap().event_id, named.event_id);
    // A name does not widen the table: an edge `verb` refuses stays refused.
    let tombstoned = BitmapFields { adjective: RowState::Tombstoned as u64, operational: 0, provenance: 0 };
    let r = admit(1, RowId(2), NounType::KGFact, RowVerb::Contest, Some(tombstoned), Some(anchor()),
        &[FieldWrite { slot: state_slot, value: RowState::Contested as i64 }], anchor(), &voc(vec![]),
        hlc(3), "t", Some("contestFromSourceRegrade"), None);
    assert!(matches!(r, Err(GateViolation::BasisViolation(_))));
}

/// A recorded name must be registered for the verb the gate checked
/// (`recorded_event_names`): a name that relabels a transition is
/// refused. The table holds two entries: `contestFromSourceRegrade` for
/// `Contest` and `regradeFromSource` for `Mutate`. The loop at the end of
/// the test pins the whole table across all twelve verbs.
#[test]
fn an_unregistered_event_name_is_refused() {
    let state_slot = FieldSlot::new(Column::Adjective, 0, 6, "state");
    let active = BitmapFields { adjective: 0, operational: 0, provenance: 0 };
    for name in ["contestFromSourceRegrade", "tombstone", "grantIssued", "mutate2"] {
        let r = admit(1, RowId(2), NounType::Drawer, RowVerb::Mutate, Some(active), Some(anchor()), &[],
            anchor(), &voc(vec![]), hlc(1), "t", Some(name), None);
        match r {
            Err(GateViolation::UnregisteredEventName(verb, event)) => assert_eq!((verb.as_str(), event.as_str()), ("mutate", name)),
            other => panic!("expected UnregisteredEventName for {name}, got {other:?}"),
        }
    }
    let accepted = BitmapFields { adjective: RowState::Accepted as u64, operational: 0, provenance: 0 };
    let r = admit(1, RowId(2), NounType::KGFact, RowVerb::Contest, Some(accepted), Some(anchor()),
        &[FieldWrite { slot: state_slot, value: RowState::Contested as i64 }], anchor(), &voc(vec![]), hlc(1), "t",
        Some("anything"), None);
    assert!(matches!(r, Err(GateViolation::UnregisteredEventName(_, _))));
    // The verb's own token is always admitted as a name.
    let own = admit(1, RowId(2), NounType::Drawer, RowVerb::Mutate, Some(active), Some(anchor()), &[],
        anchor(), &voc(vec![]), hlc(1), "t", Some("mutate"), None).unwrap();
    assert_eq!(own.verb, "mutate");
    assert_eq!(GateViolation::UnregisteredEventName("mutate".into(), "tombstone".into()).to_string(),
        "event name 'tombstone' is not registered for verb 'mutate'");
    // Pin the whole table: Contest and Mutate each have their one name, every other verb has none.
    // Limitation: RowVerb exposes no enumerable production list (SubstrateTypes offers
    // token() only), so the twelve verbs below are hand-listed. A thirteenth RowVerb is
    // not caught by this loop until it is added to this array.
    let all_verbs: [RowVerb; 12] = [
        RowVerb::Capture, RowVerb::Observe, RowVerb::Mutate, RowVerb::Retract,
        RowVerb::Promote, RowVerb::Reject, RowVerb::Supersede, RowVerb::Decay,
        RowVerb::Expire, RowVerb::Contest, RowVerb::ResolveContest, RowVerb::Tombstone,
    ];
    for v in all_verbs {
        let expected: &[&str] = match v {
            RowVerb::Contest => &["contestFromSourceRegrade"],
            RowVerb::Mutate => &["regradeFromSource"],
            _ => &[],
        };
        assert_eq!(recorded_event_names(v), expected, "registry entry for {}", v.token());
    }
}

/// `regradeFromSource` is registered for `Mutate`, so a Mutate on an Active
/// row may record it and the event id is over the recorded name. The name
/// does not relax the transition check: a Mutate from Tombstoned has no edge
/// and is refused as `IllegalTransition`.
#[test]
fn a_mutate_may_record_regrade_from_source() {
    let active = BitmapFields { adjective: 0, operational: 0, provenance: 0 };
    let named = admit(1, RowId(2), NounType::KGFact, RowVerb::Mutate, Some(active), Some(anchor()),
        &[], anchor(), &voc(vec![]), hlc(1), "t", Some("regradeFromSource"), None)
        .expect("Active --Mutate--> Active may record regradeFromSource");
    assert_eq!(named.verb, "regradeFromSource");
    assert_eq!(named.event_id, content_id(1, RowId(2), &hlc(1), "regradeFromSource",
        named.after_bitmaps, anchor()));
    let plain = admit(1, RowId(2), NounType::KGFact, RowVerb::Mutate, Some(active), Some(anchor()),
        &[], anchor(), &voc(vec![]), hlc(1), "t", None, None).unwrap();
    assert_ne!(named.event_id, plain.event_id);
    let tombstoned = BitmapFields { adjective: RowState::Tombstoned as u64, operational: 0, provenance: 0 };
    let r = admit(1, RowId(2), NounType::KGFact, RowVerb::Mutate, Some(tombstoned), Some(anchor()),
        &[], anchor(), &voc(vec![]), hlc(1), "t", Some("regradeFromSource"), None);
    assert!(
        matches!(r, Err(GateViolation::BasisViolation(row_state::RowStateError::IllegalTransition(
            RowState::Tombstoned, RowVerb::Mutate)))),
        "expected IllegalTransition(Tombstoned, Mutate), got {r:?}"
    );
}

/// `regradeFromSource` is registered for `Mutate` only. Under `Contest` and
/// `Tombstone` the name check refuses it before any transition check runs,
/// so the name cannot relabel another verb's transition.
#[test]
fn regrade_from_source_is_refused_under_other_verbs() {
    let state_slot = FieldSlot::new(Column::Adjective, 0, 6, "state");
    let accepted = BitmapFields { adjective: RowState::Accepted as u64, operational: 0, provenance: 0 };
    let contest = admit(1, RowId(2), NounType::KGFact, RowVerb::Contest, Some(accepted), Some(anchor()),
        &[FieldWrite { slot: state_slot, value: RowState::Contested as i64 }], anchor(), &voc(vec![]),
        hlc(1), "t", Some("regradeFromSource"), None);
    match contest {
        Err(GateViolation::UnregisteredEventName(verb, event)) =>
            assert_eq!((verb.as_str(), event.as_str()), ("contest", "regradeFromSource")),
        other => panic!("expected UnregisteredEventName for contest, got {other:?}"),
    }
    let active = BitmapFields { adjective: 0, operational: 0, provenance: 0 };
    let tombstone = admit(1, RowId(2), NounType::KGFact, RowVerb::Tombstone, Some(active), Some(anchor()),
        &[], anchor(), &voc(vec![]), hlc(1), "t", Some("regradeFromSource"), None);
    match tombstone {
        Err(GateViolation::UnregisteredEventName(verb, event)) =>
            assert_eq!((verb.as_str(), event.as_str()), ("tombstone", "regradeFromSource")),
        other => panic!("expected UnregisteredEventName for tombstone, got {other:?}"),
    }
}

#[test]
fn freeze_rejects_overlap() {
    let a = FieldSlot::new(Column::Operational, 0, 4, "a");
    let b = FieldSlot::new(Column::Operational, 2, 4, "b");
    assert!(matches!(freeze(vec![a, b]), Err(VocabularyError::Overlap(_, _))));
}

#[test]
fn freeze_rejects_basis_collision() {
    let c = FieldSlot::new(Column::Adjective, 0, 6, "myState");
    assert!(matches!(freeze(vec![c]), Err(VocabularyError::BasisCollision(_))));
}

#[test]
fn freeze_rejects_malformed_width() {
    let bad = FieldSlot::new(Column::Operational, 60, 8, "runsPast64");
    assert!(matches!(freeze(vec![bad]), Err(VocabularyError::MalformedWidth(_))));
}

#[test]
fn freeze_accepts_clean() {
    assert!(freeze(vec![ch()]).is_ok());
}

#[test]
fn state_inconsistent_with_verb_rejected() {
    let prior = BitmapFields { adjective: 0, operational: 0, provenance: 0 }; // active
    let state_slot = FieldSlot::with_values(Column::Adjective, 0, 6, "state", &[0,1,2,3,16,17,18,19,32,33]);
    // write accepted(3) but verb=mutate (active->active). Inconsistent.
    let r = admit(1, RowId(2), NounType::Drawer, RowVerb::Mutate, Some(prior), Some(anchor()),
        &[FieldWrite { slot: state_slot, value: RowState::Accepted as i64 }], anchor(), &voc(vec![]), hlc(1), "t", None, None);
    assert!(matches!(r, Err(GateViolation::StateInconsistentWithVerb(_))));
}

#[test]
fn basis_value_rejected() {
    let prior = BitmapFields { adjective: 0, operational: 0, provenance: 0 };
    let sens = FieldSlot::with_values(Column::Adjective, 6, 6, "sensitivity", &[0,16,32,48]);
    let r = admit(1, RowId(2), NounType::Drawer, RowVerb::Mutate, Some(prior), Some(anchor()),
        &[FieldWrite { slot: sens, value: 7 }], anchor(), &voc(vec![]), hlc(1), "t", None, None);
    assert!(matches!(r, Err(GateViolation::IllegalValue(_, 7))));
}

#[test]
fn capture_requires_capture_verb() {
    let r = admit(1, RowId(2), NounType::Drawer, RowVerb::Mutate, None, None,
        &[FieldWrite { slot: ch(), value: 1 }], anchor(), &voc(vec![ch()]), hlc(1), "t", None, None);
    assert!(matches!(r, Err(GateViolation::StateInconsistentWithVerb(_))));
}

// Basis legalValues are derived from the typed AUDIT_*_VALUES constants,
// not inline literals. Verify each slot's value set equals the constant.
#[test]
fn basis_legal_values_derived_from_typed_constants() {
    let b = basis();
    let state = b.iter().find(|s| s.label == "state").unwrap();
    let sens  = b.iter().find(|s| s.label == "sensitivity").unwrap();
    let exp   = b.iter().find(|s| s.label == "exportability").unwrap();
    let trust = b.iter().find(|s| s.label == "trust").unwrap();
    assert_eq!(state.legal_values, AUDIT_STATE_VALUES.iter().copied().collect::<HashSet<_>>());
    assert_eq!(sens.legal_values,  AUDIT_SENSITIVITY_VALUES.iter().copied().collect::<HashSet<_>>());
    assert_eq!(exp.legal_values,   AUDIT_EXPORTABILITY_VALUES.iter().copied().collect::<HashSet<_>>());
    assert_eq!(trust.legal_values, AUDIT_TRUST_VALUES.iter().copied().collect::<HashSet<_>>());
}

// Pinned content-ID vector: changing the wire encoding breaks this assertion.
#[test]
fn content_id_shared_vector() {
    let cid = content_id(1, RowId(2), &hlc(7), "mutate", (0, 2, 0), anchor());
    assert_eq!(format!("{:032x}", cid), SHARED_VECTOR_HEX);
}

#[test]
fn freeze_rejects_value_exceeding_width() {
    let bad = FieldSlot::with_values(Column::Operational, 0, 2, "small", &[0, 1, 9]);
    assert!(matches!(freeze(vec![bad]), Err(VocabularyError::ValueExceedsWidth(label, 9)) if label == "small"));
}

#[test]
fn i22_secret_cannot_be_exportable_via_gate() {
    let prior = BitmapFields { adjective: 0, operational: 0, provenance: 0 };
    let writes = [
        FieldWrite { slot: FieldSlot::new(Column::Adjective, 6, 6, "sensitivity"), value: 48 },
        FieldWrite { slot: FieldSlot::new(Column::Adjective, 12, 6, "exportability"), value: 32 },
    ];
    let result = admit(1, RowId(2), NounType::Drawer, RowVerb::Mutate, Some(prior), Some(anchor()),
        &writes, anchor(), &voc(vec![]), hlc(1), "t", None, None);
    assert!(matches!(result, Err(GateViolation::BasisViolation(_))));
}

#[test]
fn content_id_changes_with_payload() {
    let mk = |value| admit(1, RowId(2), NounType::Drawer, RowVerb::Capture, None, None,
        &[FieldWrite { slot: ch(), value }], anchor(), &voc(vec![ch()]), hlc(7), "t", None, None).unwrap().event_id;
    assert_ne!(mk(2), mk(3));
}

#[test]
fn content_id_covers_hlc_node_and_logical_count() {
    let mk = |h| content_id(1, RowId(2), &h, "mutate", (0, 2, 0), anchor());
    let base = mk(HLC::new(7, 0, 0));
    assert_ne!(base, mk(HLC::new(7, 0, 1)));
    assert_ne!(base, mk(HLC::new(7, 1, 0)));
}
