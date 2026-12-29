// codechi:test rit
//! Sensitivity write-gate and estate-admission ordering: which refusals fire the reward-trace
//! dereference write and which do not.

use crate::surface::*;
use super::support::*;

/// A row above the active sensitivity ceiling must not receive a reward
/// trace when its mutation is refused.
#[test]
fn sensitivity_write_gate_does_not_dereference_refused_row() {
    use locus_kit::adjectives::AdjectiveSensitivity;
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::{CaptureFrame, MutationKind};
    use locus_kit::recall_trace_item::RecallTraceItem;
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::V2WithdrawMemoryRequest;
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    const NOW: i64 = 1_700_000_000_000_i64;
    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();
    let id_str = {
        let coord = registry.coord.lock().expect("coord lock");
        coord.capture(
            &handle,
            CaptureFrame::new(
                "sensitivity reward probe", CaptureChannel::Typed, "default",
                LatticeAnchor::udc("000"), "test", "test-embed-v1",
            ),
            NOW,
        ).expect("capture").id.clone()
    };
    let uuid = Uuid::parse_str(&id_str).expect("parse uuid");
    {
        let coord = registry.coord.lock().expect("coord lock");
        coord.insert_recall_traces_at(
            &handle,
            &[RecallTraceItem::new(
                "trace-sensitivity-reward", &id_str, "2023-11-14T22:13:20Z",
                Some(0.9), 0,
            )],
            NOW,
        ).expect("insert recall trace");
    }
    let ledger = SurfacedRecallLedger::new();
    ledger.record_surfaced(&[id_str.clone(), id_str.to_uppercase()], NOW / 1000);
    {
        let coord = registry.coord.lock().expect("coord lock");
        coord.mutate_at(
            &handle, &id_str,
            MutationKind::CorrectSensitivity(AdjectiveSensitivity::Restricted), None, NOW,
        ).expect("raise sensitivity");
    }

    let response = run_typed_mutation(
        MemoryMutationRequest::Withdraw(V2WithdrawMemoryRequest {
            memory_id: uuid, reason: None, estate_id: None,
        }),
        &registry,
        &V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write),
        NOW + 100,
        EstatePosture::Live,
        &ledger,
        &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
    ).expect("mutation refusal");

    assert_eq!(response["isError"], true);
    let probe_count = {
        let coord = registry.coord.lock().expect("coord lock");
        coord.mark_recall_used(
            &handle, &id_str, "2000-01-01T00:00:00Z", "3000-01-01T00:00:00Z",
        ).expect("probe mark_recall_used")
    };
    assert!(probe_count > 0, "above-ceiling refusal must not fire note_usage");
}


/// Ledger ordering proof: an estate-admission refusal must NOT
/// fire the reward-trace dereference write (note_usage / mark_recall_used).
///
/// Setup: seed a normal row, insert a recall trace row for it so
/// mark_recall_used has something to mark, pre-populate the
/// SurfacedRecallLedger so note_usage fires when called, then submit the
/// mutation with a mismatched estate id.
///
/// After the refused write, probe mark_recall_used with a wide window.
/// If the probe returns > 0, the trace row was NOT yet marked used, proving
/// note_usage did not fire.  If the probe returns 0, note_usage fired
/// pre-gate.
#[test]
fn estate_admission_refusal_does_not_dereference_row() {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    use locus_kit::recall_trace_item::RecallTraceItem;
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::{V2WithdrawMemoryRequest};
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    const NOW: i64 = 1_700_000_000_000_i64;

    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();

    // 1. Capture a normal row.
    let id_str = {
        let coord = registry.coord.lock().expect("coord lock");
        let d = coord.capture(
            &handle,
            CaptureFrame::new("dereference-ledger probe target",
                CaptureChannel::Typed, "default", LatticeAnchor::udc("000"),
                "test", "test-embed-v1"),
            NOW,
        ).expect("capture");
        d.id.clone()
    };
    let uuid = Uuid::parse_str(&id_str).expect("parse uuid");

    // 2. Insert a recall trace row so mark_recall_used has something to update.
    {
        let coord = registry.coord.lock().expect("coord lock");
        coord.insert_recall_traces_at(
            &handle,
            &[RecallTraceItem::new(
                "trace-ledger-test-1",
                &id_str,
                "2023-11-14T22:13:20Z", // matches NOW in ISO8601
                Some(0.9),
                0, // unused flag starts clear
            )],
            NOW,
        ).expect("insert recall trace");
    }

    // 3. Pre-populate the SurfacedRecallLedger with the drawer id (both
    //    spellings) so note_usage would call mark_recall_used if invoked.
    let ledger = SurfacedRecallLedger::new();
    ledger.record_surfaced(&[id_str.clone(), id_str.to_uppercase()], NOW / 1000);

    // 4. Run a refused write whose estate id does not match the selected estate.
    let grant_ledger = crate::sensitivity_grant_ledger::SensitivityGrantLedger::new();
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let response = run_typed_mutation(
        MemoryMutationRequest::Withdraw(V2WithdrawMemoryRequest {
            memory_id: uuid, reason: None, estate_id: Some(Uuid::new_v4()),
        }),
        &registry, &meta, NOW + 100,
        EstatePosture::Live, &ledger, &grant_ledger,
    ).expect("run_memory_mutation must not return a JSONRPCError");

    assert_eq!(
        response["isError"], true,
        "refused write must set isError=true; got: {}", response
    );

    // 6. Probe: call mark_recall_used with a window guaranteed to cover the
    //    test's trace row.  A non-zero result proves the trace row is still
    //    unused — note_usage did NOT fire.
    let probe_count = {
        let coord = registry.coord.lock().expect("coord lock");
        coord.mark_recall_used(
            &handle, &id_str,
            "2000-01-01T00:00:00Z", // since: far past
            "3000-01-01T00:00:00Z", // now: far future
        ).expect("probe mark_recall_used must not error")
    };
    assert!(
        probe_count > 0,
        "refused write must not fire note_usage — probe found {} rows \
         still unused (should be >0); note_usage fired pre-gate",
        probe_count
    );
}

/// Dereference fires on an admitted write that fails at the lower layer.
///
/// A write that clears the sensitivity ceiling (resolve_memory returns Ok)
/// but then fails for an unrelated lower-layer reason must still fire the
/// reward-trace dereference write.  The caller was entitled to name the
/// row; only a NotFound refusal (absent or above-ceiling) withholds the
/// trace.
///
/// Drive: Move with an empty wing string so reanchor returns
/// InvalidContent → Unavailable after resolve_memory succeeds.
///
/// After the call, probe mark_recall_used.  A return of 0 (nothing left to
/// mark) proves note_usage already fired — the trace rows are marked used.
/// A return > 0 means note_usage did NOT fire.
#[test]
fn sensitivity_write_gate_dereferences_admitted_lower_failure() {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    use locus_kit::recall_trace_item::RecallTraceItem;
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::V2MoveMemoryRequest;
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    const NOW: i64 = 1_700_000_000_000_i64;

    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();

    // 1. Capture a normal row (Elevated, within the default ceiling).
    let id_str = {
        let coord = registry.coord.lock().expect("coord lock");
        let d = coord.capture(
            &handle,
            CaptureFrame::new("lower-failure dereference probe target",
                CaptureChannel::Typed, "default", LatticeAnchor::udc("000"),
                "test", "test-embed-v1"),
            NOW,
        ).expect("capture");
        d.id.clone()
    };
    let uuid = Uuid::parse_str(&id_str).expect("parse uuid");

    // 2. Insert a recall trace row for the drawer.
    {
        let coord = registry.coord.lock().expect("coord lock");
        coord.insert_recall_traces_at(
            &handle,
            &[RecallTraceItem::new(
                "trace-lower-failure-1",
                &id_str,
                "2023-11-14T22:13:20Z",
                Some(0.9),
                0, // unused flag starts clear
            )],
            NOW,
        ).expect("insert recall trace");
    }

    // 3. Pre-populate the SurfacedRecallLedger so note_usage fires when called.
    let ledger = SurfacedRecallLedger::new();
    ledger.record_surfaced(&[id_str.clone(), id_str.to_uppercase()], NOW / 1000);

    // 4. Run a Move request with an empty wing string.
    //    resolve_memory succeeds (row is Elevated, within the default ceiling),
    //    but reanchor rejects the empty wing with InvalidContent → Unavailable.
    let grant_ledger = crate::sensitivity_grant_ledger::SensitivityGrantLedger::new();
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let response = run_typed_mutation(
        MemoryMutationRequest::Move(V2MoveMemoryRequest {
            memory_id: uuid,
            wing: String::new(), // empty wing → reanchor InvalidContent → Unavailable
            room: "test-room".to_owned(),
            estate_id: None,
        }),
        &registry, &meta, NOW + 100,
        EstatePosture::Live, &ledger, &grant_ledger,
    ).expect("run_memory_mutation must not return a JSONRPCError");

    assert_eq!(
        response["isError"], true,
        "lower-failure write must set isError=true; got: {}", response
    );

    // 5. Probe: note_usage should have fired before this call, so
    //    mark_recall_used finds 0 rows still unused (already marked used).
    let probe_count = {
        let coord = registry.coord.lock().expect("coord lock");
        coord.mark_recall_used(
            &handle, &id_str,
            "2000-01-01T00:00:00Z", // since: far past
            "3000-01-01T00:00:00Z", // now: far future
        ).expect("probe mark_recall_used must not error")
    };
    assert_eq!(
        probe_count, 0,
        "admitted lower-failure write must fire note_usage — probe found {} rows \
         still unused (should be 0); note_usage did not fire",
        probe_count
    );
}
