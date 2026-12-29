// codechi:test rit
// verbs_parity_vectors.rs
//
// Cross-port parity vectors for the `Substrate` verb driver
// (`substrate_lib::verbs`).
//
// These vectors pin the verb-driver requirements SUBSTRATELIB_SPEC § 7 lists:
// the forbidden-combination rules and the deterministic row-id sequence. Both
// ports apply the same rules and mint the same ids.
//
// Swift mirrors (Tests/SubstrateLibTests/), one line per vector family:
//   accepted_*                        VerbsTests.swift, testAccepted*
//   automated_and_actuator_confirm_*  VerbsParityVectorTests.swift,
//                                     testAutomatedAndActuatorConfirmImportedTrustRejected
//   reject_to_rejected_*              VerbsParityVectorTests.swift,
//                                     testRejectToRejectedIsLegalAnyTrust
//   row_id_*                          VerbsParityVectorTests.swift,
//                                     testEstateARowIdSequenceIsDeterministic and
//                                     testEstateBRowIdDropsLow64BitsOfEstate
//   mutate_with_same_state_rejected   VerbsParityVectorTests.swift, the two
//                                     testMutate*WithSameStateIsRejected tests
//   mutate_with_undeclared_state_raw_is_refused
//                                     VerbsParityVectorTests.swift,
//                                     testMutateWithUndeclaredStateRawIsRefused
//   rejected_confirm_is_refused_by_the_verb_table
//                                     VerbsParityVectorTests.swift,
//                                     testRejectedConfirmIsRefusedByTheVerbTable
// A value changed here without the same change in the Swift files is a
// conformance gap, not a local edit.
//
// Set A: the accept path. `mutate` into `accepted` applies the full
// forbidden-combination rule set (I-22, S-1, S-2, S-4), the same set the Swift
// driver reaches through `ForbiddenCombinations.check`.
//     S-1: an accepted row needs trust canonical, derived or proposed
//          (raws 3-5).
//     S-4: an accepted row needs sensitivity <= elevated (raw 16).
//   The rejection message starts with the rule id so a caller (and a test)
//   can tell which rule fired.
//
// Set B: the deterministic row-id sequence. A row id is the high 64 bits of the
// estate UUID in the high half, with a per-Substrate sequence counter (from 0)
// in the low half. Only a successful `capture` consumes a sequence number;
// `propose`, `learn` and `associate` route through `capture`; a failed capture,
// `mutate` and `withdraw` consume none.
//
// ## Bitmap layout used by the vectors (adjective bitmap)
//
//   bits  0-5  : row state   (0 active, 1 pending, 3 accepted, 32 rejected)
//   bits  6-11 : sensitivity (16 elevated, 32 restricted, 48 secret)
//   bits 12-17 : exportability (32 public)
//   bits 18-23 : trust       (0 verbatim, 1 observed, 2 imported, 3 canonical)
//
// ## Determinism
//
// Every call passes `ts: 0.0`. No clock is read here. This module shares the process with the
// telemetry module, which installs sinks, and takes no Intellectus lock. Every locked telemetry
// test installs TsFilteredSink, which keeps only its own sentinel ts, so these ts 0.0 samples
// never reach an assertion; none of this module's assertions read telemetry.

use substrate_lib::verbs::{
    LatticeAnchor, MutationKind, NounType, RowId, RowState, Substrate, SubstrateError,
};
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLC;

// ─────────────────────────────────────────────────────────────────
// Fixtures
// ─────────────────────────────────────────────────────────────────

/// Estate A: high 64 bits 0x1234_5678_9abc_def0, low 64 bits zero.
const ESTATE_A: u128 = 0x1234_5678_9abc_def0_0000_0000_0000_0000u128;

/// Estate B: low 64 bits are all ones. The allocator drops them, so the
/// first row id still has a zero low half.
const ESTATE_B: u128 = 0xabcd_ef01_2345_6789_ffff_ffff_ffff_ffffu128;

fn fresh_substrate(estate: u128) -> Substrate {
    Substrate::new(estate, HLC::new(0, 0, 1))
}

fn anchor() -> LatticeAnchor {
    LatticeAnchor::new(0x0a0a_0000_0000_0000, 0x1234)
}

fn fp() -> Fingerprint256 {
    Fingerprint256 {
        block0: 0xcafe_babe,
        block1: 0xdead_beef,
        block2: 0,
        block3: 0,
    }
}

/// Everything a rejected `mutate` must leave untouched, compared as one value
/// so a failure prints the before and after together.
#[derive(Debug, PartialEq, Eq)]
struct RowSnapshot {
    state: RowState,
    adjective_bitmap: i64,
    operational_bitmap: i64,
    provenance_bitmap: i64,
    audit_events_len: usize,
    row_count_active: i64,
}

fn snapshot(s: &Substrate, id: RowId) -> RowSnapshot {
    let row = s.rows.get(&id).expect("row must exist");
    RowSnapshot {
        state: row.state,
        adjective_bitmap: row.adjective_bitmap,
        operational_bitmap: row.operational_bitmap,
        provenance_bitmap: row.provenance_bitmap,
        audit_events_len: s.audit_events.len(),
        row_count_active: s.row_count_active,
    }
}

// ─────────────────────────────────────────────────────────────────
// Set A helpers: the accept path
// ─────────────────────────────────────────────────────────────────

/// Capture a pending proposal carrying `upper` (sensitivity / exportability /
/// trust bits), then run `mutate(kind)` to accepted with the same upper bits.
/// Returns the substrate, the row id, a snapshot taken just before the mutate,
/// and the mutate result.
fn confirm_to_accepted(
    upper: i64,
    kind: MutationKind,
) -> (Substrate, RowId, RowSnapshot, Result<(), SubstrateError>) {
    let mut s = fresh_substrate(ESTATE_A);
    // Pending (state bits = 1). S-1 and S-4 bind only while a row is
    // accepted, so this capture is legal for every `upper` the vectors use.
    let id = s
        .capture(
            NounType::Proposal, upper | 1, 0, 0, anchor(), fp(), None, None, "a", 0.0,
        )
        .expect("pending capture must succeed");
    let before = snapshot(&s, id);
    // Accepted (state bits = 3).
    let res = s.mutate(id, kind, upper | 3, None, None, "user", 0.0);
    (s, id, before, res)
}

/// Assert `mutate` into accepted is refused with a forbidden-combination error
/// whose message starts with `rule` ("S-1:" or "S-4:"), and that the refusal
/// left the row and the audit trail exactly as they were.
fn assert_accept_refused(upper: i64, kind: MutationKind, rule: &str) {
    let (s, id, before, res) = confirm_to_accepted(upper, kind);
    match &res {
        Err(SubstrateError::ForbiddenStateCombination(msg)) if msg.starts_with(rule) => {}
        other => panic!(
            "upper={upper:#x} kind={kind:?}: expected \
             Err(ForbiddenStateCombination(\"{rule}...\")), got {other:?}"
        ),
    }
    assert_eq!(
        snapshot(&s, id),
        before,
        "upper={upper:#x} kind={kind:?}: a rejected mutate must leave the row \
         state and the audit trail unchanged"
    );
}

/// Assert `mutate` into accepted succeeds and lands the row in `Accepted`.
fn assert_accept_allowed(upper: i64, kind: MutationKind) {
    let (s, id, before, res) = confirm_to_accepted(upper, kind);
    assert_eq!(
        res,
        Ok(()),
        "upper={upper:#x} kind={kind:?}: expected the mutate to succeed"
    );
    assert_eq!(s.rows.get(&id).unwrap().state, RowState::Accepted);
    assert_eq!(s.rows.get(&id).unwrap().adjective_bitmap, upper | 3);
    assert_eq!(
        s.audit_events.len(),
        before.audit_events_len + 1,
        "a successful mutate appends exactly one audit event"
    );
}

// ─────────────────────────────────────────────────────────────────
// Set A: S-1 (accepted needs trust canonical, derived or proposed)
// ─────────────────────────────────────────────────────────────────

#[test]
fn accepted_verbatim_trust_rejected() {
    // S-1: accepted + trust=verbatim(0) -> illegal.
    assert_accept_refused(0 << 18, MutationKind::Confirm, "S-1:");
}

#[test]
fn accepted_observed_trust_rejected() {
    // S-1: accepted + trust=observed(1) -> illegal.
    assert_accept_refused(1 << 18, MutationKind::Confirm, "S-1:");
}

#[test]
fn accepted_imported_trust_rejected() {
    // S-1: accepted + trust=imported(2) -> illegal.
    assert_accept_refused(2 << 18, MutationKind::Confirm, "S-1:");
}

#[test]
fn accepted_undeclared_trust_rejected() {
    // S-1: accepted + trust raw 7. Raw 7 is outside the declared trust scale
    // (0..=6), so the row is refused under S-1. It is refused even though 7 is
    // numerically above canonical (3): an undeclared trust value is not a
    // stronger trust.
    assert_accept_refused(7 << 18, MutationKind::Confirm, "S-1:");
}

#[test]
fn accepted_ambient_trust_rejected() {
    // S-1: accepted + trust=ambient(6) -> illegal. Ambient is a declared
    // trust, but S-1 admits only canonical(3), derived(4) and proposed(5)
    // (SUBSTRATELIB_SPEC § 5.2, S-1: accepted trust must be canonical, derived or proposed).
    assert_accept_refused(6 << 18, MutationKind::Confirm, "S-1:");
}

#[test]
fn accepted_canonical_trust_allowed() {
    // S-1 boundary, inclusive: accepted + trust=canonical(3) -> legal.
    assert_accept_allowed(3 << 18, MutationKind::Confirm);
}

// ─────────────────────────────────────────────────────────────────
// Set A: S-4 (accepted needs sensitivity <= elevated)
// ─────────────────────────────────────────────────────────────────

#[test]
fn accepted_restricted_sensitivity_rejected() {
    // S-4: accepted + sensitivity=restricted(32) -> illegal even with
    // canonical trust, so the rejection is S-4 and not S-1.
    assert_accept_refused((32 << 6) | (3 << 18), MutationKind::Confirm, "S-4:");
}

#[test]
fn accepted_restricted_sensitivity_refusal_text() {
    // S-4 vector: accepted + sensitivity restricted (32) with canonical trust (3).
    // Pins the full refusal payload (SPEC § 5.2), which both ports emit
    // byte for byte. The Display prefix is not part of the payload.
    let (_s, _id, _before, res) = confirm_to_accepted((32 << 6) | (3 << 18), MutationKind::Confirm);
    assert_eq!(
        res,
        Err(SubstrateError::ForbiddenStateCombination(
            "S-4: accepted row must have sensitivity <= elevated".to_string()
        ))
    );
}

#[test]
fn accepted_elevated_sensitivity_allowed() {
    // S-4 boundary, inclusive: accepted + sensitivity=elevated(16) -> legal.
    assert_accept_allowed((16 << 6) | (3 << 18), MutationKind::Confirm);
}

// ─────────────────────────────────────────────────────────────────
// Set A: every verb that reaches accepted is held to the same rules
// ─────────────────────────────────────────────────────────────────

#[test]
fn automated_and_actuator_confirm_imported_trust_rejected() {
    // Pending -> accepted is reachable by three verbs (confirm,
    // automated_confirm, actuator_confirm). All three must apply S-1: the
    // check keys on the next state, not on the verb.
    for kind in [MutationKind::AutomatedConfirm, MutationKind::ActuatorConfirm] {
        assert_accept_refused(2 << 18, kind, "S-1:");
    }
}

// ─────────────────────────────────────────────────────────────────
// Set A: S-2 positive and the same-state characterization
// ─────────────────────────────────────────────────────────────────

#[test]
fn reject_to_rejected_is_legal_any_trust() {
    // S-1 and S-4 bind only while a row is accepted, so rejecting a pending
    // proposal with trust=verbatim (upper 0) is legal. This is the S-2
    // positive case: state bits 32 encode `rejected`. S-2 cannot fail through
    // the driver, because the driver writes the state bits from the target
    // state itself.
    let mut s = fresh_substrate(ESTATE_A);
    let upper: i64 = 0;
    let id = s
        .capture(
            NounType::Proposal, upper | 1, 0, 0, anchor(), fp(), None, None, "a", 0.0,
        )
        .expect("pending capture must succeed");
    let events_before = s.audit_events.len();

    let res = s.mutate(id, MutationKind::Reject, upper | 32, None, None, "user", 0.0);

    assert_eq!(res, Ok(()), "reject to rejected must be legal at any trust");
    assert_eq!(s.rows.get(&id).unwrap().state, RowState::Rejected);
    assert_eq!(s.audit_events.len(), events_before + 1);
}

#[test]
fn mutate_with_same_state_rejected() {
    // Characterization: a mutate whose target state equals the
    // row's current state has no edge in the transition table, so it is an
    // InvalidStateTransition, never a silent no-op.

    // Pending proposal, confirm with adjective 1 (still pending).
    let mut s = fresh_substrate(ESTATE_A);
    let id = s
        .capture(NounType::Proposal, 1, 0, 0, anchor(), fp(), None, None, "a", 0.0)
        .expect("pending capture must succeed");
    let before = snapshot(&s, id);
    let res = s.mutate(id, MutationKind::Confirm, 1, None, None, "user", 0.0);
    assert!(
        matches!(res, Err(SubstrateError::InvalidStateTransition { .. })),
        "pending -> pending via confirm: expected InvalidStateTransition, got {res:?}"
    );
    assert_eq!(snapshot(&s, id), before, "rejected mutate must change nothing");

    // Active drawer, contest with adjective 0 (still active).
    let mut s = fresh_substrate(ESTATE_A);
    let id = s
        .capture(NounType::Drawer, 0, 0, 0, anchor(), fp(), None, None, "a", 0.0)
        .expect("active capture must succeed");
    let before = snapshot(&s, id);
    let res = s.mutate(id, MutationKind::Contest, 0, None, None, "user", 0.0);
    assert!(
        matches!(res, Err(SubstrateError::InvalidStateTransition { .. })),
        "active -> active via contest: expected InvalidStateTransition, got {res:?}"
    );
    assert_eq!(snapshot(&s, id), before, "rejected mutate must change nothing");
}

#[test]
fn mutate_with_undeclared_state_raw_is_refused() {
    // The adjective state field is 6 bits, and raw 7 is not a `RowState` (the
    // defined raws are 0-3, 16-19 and 32-33). The verb driver must refuse the
    // write before it consults the transition table, and the refusal must name
    // the raw so a caller can tell an undeclared state from a forbidden
    // combination.
    let mut s = fresh_substrate(ESTATE_A);
    let id = s
        .capture(NounType::Proposal, 1, 0, 0, anchor(), fp(), None, None, "a", 0.0)
        .expect("pending capture must succeed");
    let before = snapshot(&s, id);

    // State raw 7 in bits 0-5, with canonical trust (3) in bits 18-23, so the
    // undeclared state is the only defect in the write.
    let res = s.mutate(id, MutationKind::Confirm, 7 | (3 << 18), None, None, "user", 0.0);

    match &res {
        Err(SubstrateError::ForbiddenStateCombination(m)) => {
            assert_eq!(m.as_str(), "unknown state raw 7", "refusal message");
        }
        other => panic!(
            "expected Err(ForbiddenStateCombination(\"unknown state raw 7\")), got {other:?}"
        ),
    }
    assert_eq!(
        snapshot(&s, id),
        before,
        "a refused mutate must leave the row state and the audit trail unchanged"
    );
}

// ─────────────────────────────────────────────────────────────────
// Set A: a rejected row reaches only tombstoned (S-16)
// ─────────────────────────────────────────────────────────────────

#[test]
fn rejected_confirm_is_refused_by_the_verb_table() {
    // S-16; SUBSTRATELIB_SPEC § 5.2 (the § 10 verb table): a rejected row
    // reaches only tombstoned, so confirm is refused.
    let mut s = fresh_substrate(ESTATE_A);
    let upper: i64 = 0;
    let id = s
        .capture(
            NounType::Proposal, upper | 1, 0, 0, anchor(), fp(), None, None, "a", 0.0,
        )
        .expect("pending capture must succeed");
    s.mutate(id, MutationKind::Reject, upper | 32, None, None, "user", 0.0)
        .expect("reject to rejected must be legal at any trust");
    assert_eq!(s.rows.get(&id).unwrap().state, RowState::Rejected);
    let before = snapshot(&s, id);

    // Trust canonical (3) with state accepted (3) is a target S-1 and S-4 both
    // admit, so without S-16 this confirm would succeed: the verb table is the
    // only check that can refuse it.
    let res = s.mutate(id, MutationKind::Confirm, (3 << 18) | 3, None, None, "user", 0.0);

    assert_eq!(
        res,
        Err(SubstrateError::InvalidStateTransition {
            from: RowState::Rejected,
            to: RowState::Accepted,
            verb: "confirm".to_string(),
        }),
        "rejected --confirm--> accepted must be refused by the verb table"
    );
    assert_eq!(
        snapshot(&s, id),
        before,
        "a refused confirm must leave the rejected row and the audit trail unchanged"
    );
}

// ─────────────────────────────────────────────────────────────────
// Set B: deterministic row-id sequence
// ─────────────────────────────────────────────────────────────────

/// Assert the most recent audit event is a `capture` for `id`, so the event's
/// row id equals the id the verb returned.
fn assert_last_event_is_capture_of(s: &Substrate, id: RowId, step: &str) {
    let ev = s
        .audit_events
        .last()
        .unwrap_or_else(|| panic!("{step}: a successful capture must append an audit event"));
    assert_eq!(ev.verb, "capture", "{step}: audit verb");
    assert_eq!(ev.row_id, id, "{step}: audit event row id must equal the returned id");
}

#[test]
fn row_id_sequence_fixed_vector() {
    let mut s = fresh_substrate(ESTATE_A);
    let high: u128 = 0x1234_5678_9abc_def0u128 << 64;

    // 1. capture Drawer, adjective 0 -> sequence 0.
    let id1 = s
        .capture(NounType::Drawer, 0, 0, 0, anchor(), fp(), None, None, "a", 0.0)
        .expect("step 1: capture must succeed");
    assert_eq!(id1, RowId(0x1234_5678_9abc_def0_0000_0000_0000_0000), "step 1");
    assert_eq!(id1, RowId(high), "step 1: high half is the estate's high 64 bits");
    assert_last_event_is_capture_of(&s, id1, "step 1");

    // 2. propose (adjective 1, pending) -> sequence 1.
    let id2 = s
        .propose(1, 0, 0, anchor(), fp(), "a", 0.0)
        .expect("step 2: propose must succeed");
    assert_eq!(id2, RowId(0x1234_5678_9abc_def0_0000_0000_0000_0001), "step 2");
    assert_last_event_is_capture_of(&s, id2, "step 2");

    // 3. capture with a null lattice anchor -> MissingLatticeAnchor; the
    //    failed capture consumes no sequence number and appends no event.
    let events_before = s.audit_events.len();
    let res = s.capture(
        NounType::Drawer, 0, 0, 0, LatticeAnchor::new(0, 0), fp(), None, None, "a", 0.0,
    );
    assert_eq!(res, Err(SubstrateError::MissingLatticeAnchor), "step 3");
    assert_eq!(s.audit_events.len(), events_before, "step 3: no audit event on failure");

    // 4. capture with the forbidden secret + public combination (I-22) ->
    //    ForbiddenStateCombination; again no sequence number is consumed.
    let res = s.capture(
        NounType::Drawer, (48 << 6) | (32 << 12), 0, 0, anchor(), fp(), None, None, "a", 0.0,
    );
    assert!(
        matches!(res, Err(SubstrateError::ForbiddenStateCombination(_))),
        "step 4: expected ForbiddenStateCombination, got {res:?}"
    );
    assert_eq!(s.audit_events.len(), events_before, "step 4: no audit event on failure");

    // 5. learn (adjective 0, active) -> sequence 2. A LearnedReference row has
    //    no extra precondition, so adjective 0 is enough.
    let id3 = s
        .learn(0, 0, 0, anchor(), fp(), "a", 0.0)
        .expect("step 5: learn must succeed");
    assert_eq!(id3, RowId(0x1234_5678_9abc_def0_0000_0000_0000_0002), "step 5");
    assert_last_event_is_capture_of(&s, id3, "step 5");

    // 6. associate(id1, id2, ...) with adjective 0 -> sequence 3. The two
    //    endpoint ids are not part of the minted id.
    let id4 = s
        .associate(id1, id2, 0, 1.0, 0, 0, 0, anchor(), fp(), "a", 0.0)
        .expect("step 6: associate must succeed");
    assert_eq!(id4, RowId(0x1234_5678_9abc_def0_0000_0000_0000_0003), "step 6");
    assert_last_event_is_capture_of(&s, id4, "step 6");

    // 7. withdraw id1 -> Ok; withdraw writes an event but consumes no id.
    s.withdraw(id1, "user", 0.0).expect("step 7: withdraw must succeed");
    assert_eq!(s.rows.get(&id1).unwrap().state, RowState::Withdrawn, "step 7");
    assert_eq!(
        s.audit_events.last().expect("step 7: withdraw appends an event").row_id,
        id1,
        "step 7: the withdraw event names the withdrawn row"
    );

    // 8. capture Drawer, adjective 0 -> sequence 4: steps 3, 4 and 7 left the
    //    counter where step 6 put it.
    let id5 = s
        .capture(NounType::Drawer, 0, 0, 0, anchor(), fp(), None, None, "a", 0.0)
        .expect("step 8: capture must succeed");
    assert_eq!(id5, RowId(0x1234_5678_9abc_def0_0000_0000_0000_0004), "step 8");
    assert_last_event_is_capture_of(&s, id5, "step 8");

    // Every successful capture left exactly one `capture` event, in id order.
    let capture_event_ids: Vec<RowId> = s
        .audit_events
        .iter()
        .filter(|e| e.verb == "capture")
        .map(|e| e.row_id)
        .collect();
    assert_eq!(capture_event_ids, vec![id1, id2, id3, id4, id5]);
}

fn run_fixed_sequence(s: &mut Substrate) -> Vec<Result<Option<RowId>, SubstrateError>> {
    let first = s.capture(NounType::Drawer, 0, 0, 0, anchor(), fp(), None, None, "a", 0.0);
    let row1 = first.as_ref().copied().unwrap_or(RowId(0));
    let second = s.propose(1, 0, 0, anchor(), fp(), "a", 0.0);
    let row2 = second.as_ref().copied().unwrap_or(RowId(0));
    vec![
        first.map(Some),
        second.map(Some),
        s.capture(NounType::Drawer, 0, 0, 0, LatticeAnchor::new(0, 0), fp(), None, None, "a", 0.0).map(Some),
        s.capture(NounType::Drawer, (48 << 6) | (32 << 12), 0, 0, anchor(), fp(), None, None, "a", 0.0).map(Some),
        s.learn(0, 0, 0, anchor(), fp(), "a", 0.0).map(Some),
        s.associate(row1, row2, 0, 1.0, 0, 0, 0, anchor(), fp(), "a", 0.0).map(Some),
        s.withdraw(row1, "user", 0.0).map(|()| None),
        s.capture(NounType::Drawer, 0, 0, 0, anchor(), fp(), None, None, "a", 0.0).map(Some),
    ]
}

#[test]
fn two_substrates_on_same_estate_produce_identical_ids_and_event_ids() {
    let mut a = fresh_substrate(ESTATE_A);
    let mut b = fresh_substrate(ESTATE_A);
    let outcomes_a = run_fixed_sequence(&mut a);
    let outcomes_b = run_fixed_sequence(&mut b);

    assert_eq!(outcomes_a.len(), 8);
    assert_eq!(outcomes_b.len(), 8);
    assert_eq!(a.audit_events.len(), 6);
    assert_eq!(b.audit_events.len(), 6);
    for (index, (outcome_a, outcome_b)) in outcomes_a.iter().zip(&outcomes_b).enumerate() {
        assert_eq!(outcome_a, outcome_b, "step {}", index + 1);
    }
    for (index, (event_a, event_b)) in a.audit_events.iter().zip(&b.audit_events).enumerate() {
        assert_eq!(event_a.row_id, event_b.row_id, "audit event {index} row_id");
        assert_eq!(event_a.event_id, event_b.event_id, "audit event {index} event_id");
    }
}

#[test]
fn row_id_estate_low_64_bits_dropped() {
    // Only the estate's high 64 bits enter the id. ESTATE_B's low 64 bits are
    // all ones; none of them may leak into the sequence half.
    let mut s = fresh_substrate(ESTATE_B);

    let first = s
        .capture(NounType::Drawer, 0, 0, 0, anchor(), fp(), None, None, "a", 0.0)
        .expect("first capture must succeed");
    assert_eq!(first, RowId(0xabcd_ef01_2345_6789_0000_0000_0000_0000));
    assert_last_event_is_capture_of(&s, first, "estate B, first capture");

    let second = s
        .capture(NounType::Drawer, 0, 0, 0, anchor(), fp(), None, None, "a", 0.0)
        .expect("second capture must succeed");
    assert_eq!(second, RowId(0xabcd_ef01_2345_6789_0000_0000_0000_0001));
    assert_last_event_is_capture_of(&s, second, "estate B, second capture");
}
