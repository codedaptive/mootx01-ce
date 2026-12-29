// codechi:test rit
use super::*;

fn fresh_substrate() -> Substrate {
    let estate = 0x1234_5678_9abc_def0_0000_0000_0000_0000u128;
    Substrate::new(estate, HLC::new(0, 0, 1))
}

fn dummy_fp() -> Fingerprint256 {
    Fingerprint256 { block0: 0, block1: 0, block2: 0, block3: 0 }
}

fn anchor() -> LatticeAnchor {
    LatticeAnchor::new(0x0a0a_0000_0000_0000, 0x1234)
}

#[test]
fn capture_creates_active_row() {
    let mut s = fresh_substrate();
    let id = s
        .capture(
            NounType::Drawer,
            0, 0, 0, anchor(), dummy_fp(), None, None, "test",
            0.0, // ts: non-telemetry test, 0.0 is discarded by any ts-filtered sink
        )
        .unwrap();
    assert_eq!(s.rows.get(&id).unwrap().state, RowState::Active);
    assert_eq!(s.row_count_active, 1);
    assert_eq!(s.audit_events.len(), 1);
    assert_eq!(s.audit_events[0].verb, "capture");
}

#[test]
fn capture_proposal_creates_pending() {
    let mut s = fresh_substrate();
    let id = s
        .propose(1, 0, 0, anchor(), dummy_fp(), "agent", 0.0)
        .unwrap();
    assert_eq!(s.rows.get(&id).unwrap().state, RowState::Pending);
}

#[test]
fn capture_without_anchor_fails() {
    let mut s = fresh_substrate();
    let res = s.capture(
        NounType::Drawer, 0, 0, 0,
        LatticeAnchor::new(0, 0), dummy_fp(), None, None, "test", 0.0,
    );
    assert_eq!(res, Err(SubstrateError::MissingLatticeAnchor));
}

#[test]
fn mutate_confirm_pending_to_accepted() {
    let mut s = fresh_substrate();
    // Accepted requires trust canonical, derived or proposed (S-1), so trust
    // is canonical (raw 3).
    let adj_pending: i64 = 1 | (3 << 18); // state=pending(1), trust=canonical(3)
    let id = s
        .capture(NounType::Proposal, adj_pending, 0, 0, anchor(), dummy_fp(), None, None, "a", 0.0)
        .unwrap();
    let adj_accepted: i64 = 3 | (3 << 18); // state=accepted(3), trust=canonical(3)
    s.mutate(id, MutationKind::Confirm, adj_accepted, None, None, "user", 0.0).unwrap();
    assert_eq!(s.rows.get(&id).unwrap().state, RowState::Accepted);
    assert_eq!(s.audit_events.len(), 2);
    assert!(s.audit_events[1].verb.contains("confirm"));
}

#[test]
fn mutate_rejects_invalid_transition() {
    let mut s = fresh_substrate();
    let adj_active: i64 = 0;
    let id = s
        .capture(NounType::Drawer, adj_active, 0, 0, anchor(), dummy_fp(), None, None, "a", 0.0)
        .unwrap();
    // Active → pending is not a legal transition.
    let adj_pending: i64 = 1;
    let res = s.mutate(id, MutationKind::Confirm, adj_pending, None, None, "user", 0.0);
    assert!(matches!(res, Err(SubstrateError::InvalidStateTransition { .. })));
}

#[test]
fn forbidden_secret_public_combo_rejected() {
    let mut s = fresh_substrate();
    // sensitivity=48 (bits 6-11) AND exportability=32 (bits 12-17).
    let adj: i64 = (48i64 << 6) | (32i64 << 12);
    let res = s.capture(
        NounType::Drawer, adj, 0, 0, anchor(), dummy_fp(), None, None, "test", 0.0,
    );
    assert!(matches!(res, Err(SubstrateError::ForbiddenStateCombination(_))));
}

#[test]
fn expunge_tombstones_and_clears_content() {
    let mut s = fresh_substrate();
    let id = s
        .capture(NounType::Drawer, 0, 0, 0, anchor(), dummy_fp(), None,
                  Some(b"hello".to_vec()), "test", 0.0)
        .unwrap();
    s.expunge(id, "GDPR-request", "user", 0.0).unwrap();
    let row = s.rows.get(&id).unwrap();
    assert_eq!(row.state, RowState::Tombstoned);
    assert!(row.content.is_none());
    assert_eq!(s.row_count_active, 0);
}

#[test]
fn expunge_tombstoned_row_fails() {
    let mut s = fresh_substrate();
    let id = s
        .capture(NounType::Drawer, 0, 0, 0, anchor(), dummy_fp(), None, None, "test", 0.0)
        .unwrap();
    s.expunge(id, "first", "user", 0.0).unwrap();
    let res = s.expunge(id, "second", "user", 0.0);
    assert!(matches!(res, Err(SubstrateError::AlreadyTombstoned(_))));
}

#[test]
fn withdraw_active_to_withdrawn() {
    let mut s = fresh_substrate();
    let id = s
        .capture(NounType::Drawer, 0, 0, 0, anchor(), dummy_fp(), None, None, "test", 0.0)
        .unwrap();
    s.withdraw(id, "user", 0.0).unwrap();
    assert_eq!(s.rows.get(&id).unwrap().state, RowState::Withdrawn);
    // Re-confirm to active per cookbook (withdrawn, confirm → active).
    let adj_active: i64 = 0;
    s.mutate(id, MutationKind::Confirm, adj_active, None, None, "user", 0.0).unwrap();
    assert_eq!(s.rows.get(&id).unwrap().state, RowState::Active);
}

#[test]
fn recall_filters_by_predicate() {
    let mut s = fresh_substrate();
    s.capture(NounType::Drawer, 0, 0, 0, anchor(), dummy_fp(), None, None, "a", 0.0).unwrap();
    s.capture(NounType::AmbientSample, 0, 0, 0, anchor(), dummy_fp(), None, None, "a", 0.0).unwrap();
    let drawers = s.recall(|r| r.noun_type == NounType::Drawer, None, 0.0);
    assert_eq!(drawers.len(), 1);
}

#[test]
fn audit_events_advance_hlc() {
    let mut s = fresh_substrate();
    let h0 = s.hlc;
    s.capture(NounType::Drawer, 0, 0, 0, anchor(), dummy_fp(), None, None, "a", 0.0).unwrap();
    let h1 = s.hlc;
    s.capture(NounType::Drawer, 0, 0, 0, anchor(), dummy_fp(), None, None, "a", 0.0).unwrap();
    let h2 = s.hlc;
    assert!(h0 < h1);
    assert!(h1 < h2);
}

#[test]
fn deterministic_row_ids_across_calls() {
    // Same estate uuid + same call sequence → same row IDs.
    let mut s1 = Substrate::new(0xabcd_ef01_2345_6789_0000_0000_0000_0000, HLC::new(0, 0, 1));
    let mut s2 = Substrate::new(0xabcd_ef01_2345_6789_0000_0000_0000_0000, HLC::new(0, 0, 1));
    let id1 = s1.capture(NounType::Drawer, 0, 0, 0, anchor(), dummy_fp(), None, None, "a", 0.0).unwrap();
    let id2 = s2.capture(NounType::Drawer, 0, 0, 0, anchor(), dummy_fp(), None, None, "a", 0.0).unwrap();
    assert_eq!(id1, id2);
}

// ============================================================
// Matrix tests
// ============================================================

#[test]
fn capture_updates_matrix_f_and_o() {
    let mut s = fresh_substrate();
    // adj=0x07 sets bits 0,1,2 of field 0. op=0x01 sets bit 0
    // of field 12. prov=0 contributes nothing.
    s.capture(NounType::Drawer, 0x07, 0x01, 0, anchor(), dummy_fp(),
              None, None, "test", 0.0).unwrap();

    // F-matrix: field 0 bits 0,1,2 each have count 1.
    assert_eq!(s.matrix_f.get(0, 0), 1);
    assert_eq!(s.matrix_f.get(0, 1), 1);
    assert_eq!(s.matrix_f.get(0, 2), 1);
    assert_eq!(s.matrix_f.get(0, 3), 0);
    // Field 12 (operational column start) bit 0 has count 1.
    assert_eq!(s.matrix_f.get(12, 0), 1);

    // O-matrix: non-zero entry count > 0 after a capture with
    // non-zero bitmaps.
    assert!(s.matrix_o.entry_count() > 0);

    // T-matrix: untouched by verbs.
    assert_eq!(s.matrix_t, MatrixT::default());
}

#[test]
fn mutate_updates_matrix_f_delta() {
    let mut s = fresh_substrate();
    // Capture as Proposal (Pending state). adj=0x01 (state=Pending).
    let id = s.capture(NounType::Proposal, 0x01, 0x01, 0, anchor(),
                       dummy_fp(), None, None, "test", 0.0).unwrap();
    // Field 0 bit 0 and field 12 bit 0 each have count 1.
    assert_eq!(s.matrix_f.get(0, 0), 1);
    assert_eq!(s.matrix_f.get(12, 0), 1);

    // Confirm: Pending→Accepted (raw 3). Accepted requires trust
    // canonical, derived or proposed (S-1), so the trust field (bits
    // 18-23) holds canonical (raw 3).
    // adj = 0x03 | (3 << 18) = 0xC0003. Op stays 0x01.
    let new_adj: i64 = 0x03 | (3 << 18);
    s.mutate(id, MutationKind::Confirm, new_adj, Some(0x01), None,
             "test", 0.0).unwrap();
    // Adj field 0: bit 0 stays (set in both old and new).
    // Bit 1 added by new adj (0x03 has bits 0,1).
    assert_eq!(s.matrix_f.get(0, 0), 1);
    assert_eq!(s.matrix_f.get(0, 1), 1);
    // Trust field at field 3 (bits 18-23, field_idx = 18/6 = 3): raw 3
    // sets bits 0 and 1, both zero before the mutate.
    assert_eq!(s.matrix_f.get(3, 0), 1);
    assert_eq!(s.matrix_f.get(3, 1), 1);
    // Op field 12 bit 0 unchanged (still 0x01 before and after).
    assert_eq!(s.matrix_f.get(12, 0), 1);
}

#[test]
fn expunge_decrements_matrix_f() {
    let mut s = fresh_substrate();
    let id = s.capture(NounType::Drawer, 0x01, 0, 0, anchor(),
                       dummy_fp(), None, None, "test", 0.0).unwrap();
    assert_eq!(s.matrix_f.get(0, 0), 1);

    s.expunge(id, "test-reason", "test", 0.0).unwrap();
    // F-matrix decremented back to zero for the captured bitmap.
    assert_eq!(s.matrix_f.get(0, 0), 0);
    assert_eq!(s.matrix_f.total_count(), 0);
}

#[test]
fn matrix_f_net_zero_after_capture_expunge_cycle() {
    let mut s = fresh_substrate();
    let id1 = s.capture(NounType::Drawer, 0x3F, 0x3F, 0x3F, anchor(),
                        dummy_fp(), None, None, "a", 0.0).unwrap();
    let id2 = s.capture(NounType::Drawer, 0x07, 0x01, 0, anchor(),
                        dummy_fp(), None, None, "a", 0.0).unwrap();
    s.expunge(id1, "r", "a", 0.0).unwrap();
    s.expunge(id2, "r", "a", 0.0).unwrap();
    // All rows removed → F-matrix should be back to all zeros.
    assert_eq!(s.matrix_f.total_count(), 0);
}

// Withdraw must update matrix_f and matrix_o: it changes the state field,
// and skipping the delta would leave the bucket counts stale.
#[test]
fn withdraw_updates_matrix_f_and_o() {
    let mut s = fresh_substrate();
    let id = s.capture(NounType::Drawer, 0, 0, 0, anchor(),
                       dummy_fp(), None, None, "test", 0.0).unwrap();
    let f_before = s.matrix_f.clone();
    let o_before = s.matrix_o.clone();

    s.withdraw(id, "user", 0.0).unwrap();

    // Withdraw changes the state field in adjective bits 0-5 (from
    // 0/active to 18/withdrawn), so matrix_f and matrix_o must differ
    // from their pre-withdraw snapshots. A no-op delta would leave them
    // identical.
    assert_ne!(
        s.matrix_f, f_before,
        "matrix_f must be updated by withdraw"
    );
    assert_ne!(
        s.matrix_o, o_before,
        "matrix_o must be updated by withdraw"
    );
}

#[test]
fn verb_audit_event_id_is_deterministic_not_random() {
    let mut s = fresh_substrate();
    s.capture(NounType::Drawer, 0, 0, 0, anchor(), dummy_fp(), None, None, "test", 0.0).unwrap();
    let e = &s.audit_events[0];
    assert_eq!(e.event_id, crate::audit_gate::content_id(e.estate_uuid, e.row_id, &e.hlc, &e.verb, e.after_bitmaps, e.after_lattice_anchor));
}

#[test]
fn reanchor_moves_anchor_and_records_event() {
    let mut s = fresh_substrate();
    let id = s.capture(NounType::Drawer, 3 << 18, 7, 9, anchor(), dummy_fp(), None, None, "test", 0.0).unwrap();
    let count = s.audit_events.len();
    let next = LatticeAnchor::new(42, 7);
    assert_eq!(s.reanchor(id, next, "test", 0.0), Ok(()));
    let row = &s.rows[&id];
    assert_eq!(row.lattice_anchor, next);
    assert_eq!((row.adjective_bitmap, row.operational_bitmap, row.provenance_bitmap), (3 << 18, 7, 9));
    assert_eq!(s.audit_events.len(), count + 1);
    let event = s.audit_events.last().unwrap();
    assert_eq!(event.verb, "reanchor");
    assert_eq!(event.before_lattice_anchor, Some(anchor()));
    assert_eq!(event.after_lattice_anchor, next);
}

#[test]
fn reanchor_unknown_row_fails() {
    let mut s = fresh_substrate();
    let id = RowId(0x99);
    let count = s.audit_events.len();
    assert_eq!(s.reanchor(id, anchor(), "test", 0.0), Err(SubstrateError::RowNotFound(id)));
    assert_eq!(s.audit_events.len(), count);
}

#[test]
fn mutate_unknown_row_fails() {
    let mut s = fresh_substrate();
    let id = RowId(0x99);
    let count = s.audit_events.len();
    assert_eq!(s.mutate(id, MutationKind::Confirm, 0, None, None, "test", 0.0), Err(SubstrateError::RowNotFound(id)));
    assert_eq!(s.audit_events.len(), count);
}

#[test]
fn withdraw_unknown_row_fails() {
    let mut s = fresh_substrate();
    let id = RowId(0x99);
    let count = s.audit_events.len();
    assert_eq!(s.withdraw(id, "test", 0.0), Err(SubstrateError::RowNotFound(id)));
    assert_eq!(s.audit_events.len(), count);
}

#[test]
fn expunge_unknown_row_fails() {
    let mut s = fresh_substrate();
    let id = RowId(0x99);
    let count = s.audit_events.len();
    assert_eq!(s.expunge(id, "test", "test", 0.0), Err(SubstrateError::RowNotFound(id)));
    assert_eq!(s.audit_events.len(), count);
}

#[test]
fn reanchor_tombstoned_row_fails() {
    let mut s = fresh_substrate();
    let id = s.capture(NounType::Drawer, 0, 0, 0, anchor(), dummy_fp(), None, None, "test", 0.0).unwrap();
    s.expunge(id, "test", "test", 0.0).unwrap();
    assert_eq!(s.reanchor(id, anchor(), "test", 0.0), Err(SubstrateError::AlreadyTombstoned(id)));
}

#[test]
fn reanchor_without_anchor_fails() {
    let mut s = fresh_substrate();
    let id = s.capture(NounType::Drawer, 0, 0, 0, anchor(), dummy_fp(), None, None, "test", 0.0).unwrap();
    assert_eq!(s.reanchor(id, LatticeAnchor::new(0, 0), "test", 0.0), Err(SubstrateError::MissingLatticeAnchor));
    assert_eq!(s.rows[&id].lattice_anchor, anchor());
}

#[test]
fn expunge_accepted_row_is_refused() {
    let mut s = fresh_substrate();
    let content = b"preserve me".to_vec();
    let id = s.capture(NounType::Proposal, 1 | (3 << 18), 0, 0, anchor(), dummy_fp(), None, Some(content.clone()), "test", 0.0).unwrap();
    s.mutate(id, MutationKind::Confirm, 3 | (3 << 18), None, None, "test", 0.0).unwrap();
    let count = s.audit_events.len();
    assert_eq!(s.expunge(id, "test", "test", 0.0), Err(SubstrateError::InvalidStateTransition {
        from: RowState::Accepted, to: RowState::Tombstoned, verb: "expunge".into(),
    }));
    assert_eq!(s.rows[&id].state, RowState::Accepted);
    assert_eq!(s.rows[&id].content, Some(content));
    assert_eq!(s.audit_events.len(), count);
}

#[test]
fn expunge_event_records_tombstoned_state() {
    let mut s = fresh_substrate();
    let id = s.capture(NounType::Drawer, 0, 0, 0, anchor(), dummy_fp(), None, None, "test", 0.0).unwrap();
    s.expunge(id, "test", "test", 0.0).unwrap();
    let event = s.audit_events.last().unwrap();
    assert_eq!(event.verb, "expunge");
    assert_eq!(event.after_bitmaps.0 & 0x3F, 33);
}
