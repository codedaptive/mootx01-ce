// codechi:test rit
//! Unit tests for the ever-accepted gate on erase and reject, and the erase a never-accepted memory keeps.

use crate::surface::*;
use super::support::*;

/// S-3 protects the row: the two-call route, contest,
/// supersede or withdraw an accepted memory and then erase it with
/// confirmation true, is refused with `gate_refused` naming the owner
/// path, and the memory survives. Every step is an agent call except the
/// acceptance.
#[test]
fn ever_accepted_erase_is_refused_after_each_exit() {
    use locus_kit::adjectives::Trust;
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::{CaptureFrame, MutationKind};
    use crate::estate_registry::EstateRegistry;
    use crate::v2::memory_mutations::{
        V2EraseMemoryRequest, V2UpdateMemoryRequest, V2UpdateMutation, V2WithdrawMemoryRequest,
    };
    const NOW: i64 = 1_700_000_000_000_i64;
    for exit in ["contest", "supersede", "withdraw"] {
        let registry = EstateRegistry::new_inmemory();
        let handle = registry.default.handle.clone();
        let id: String = {
            let coord = registry.coord.lock().expect("coord lock");
            let d = coord.capture(&handle, CaptureFrame::new(
                &format!("accepted then {exit}"), CaptureChannel::Typed, "default",
                LatticeAnchor::udc("000"), "test", "test-embed-v1"), NOW).expect("capture");
            coord.mutate_at(&handle, &d.id, MutationKind::CorrectTrust(Trust::Canonical), None, NOW).expect("trust");
            coord.mutate_at(&handle, &d.id, MutationKind::Accept, None, NOW).expect("accept");
            d.id.clone()
        };
        let memory_id = Uuid::parse_str(&id).expect("uuid");
        let leave = match exit {
            "withdraw" => MemoryMutationRequest::Withdraw(V2WithdrawMemoryRequest {
                memory_id, reason: None, estate_id: None }),
            _ => MemoryMutationRequest::Update(V2UpdateMemoryRequest {
                memory_id,
                mutation: if exit == "contest" { V2UpdateMutation::Contest } else { V2UpdateMutation::Supersede },
                note: None, estate_id: None }),
        };
        let left = ever_accepted_call(&registry, leave, NOW + 100);
        assert_ne!(left["isError"], true, "{exit}: the exit is an agent call that succeeds: {left}");
        let erase = ever_accepted_call(&registry, MemoryMutationRequest::Erase(V2EraseMemoryRequest {
            memory_id, confirmation: true, reason: None, estate_id: None }), NOW + 200);
        let error = &erase["structuredContent"]["error"];
        assert_eq!(error["code"], "gate_refused", "{exit}: {erase}");
        assert_eq!(error["message"], crate::interface_tools::EVER_ACCEPTED_ERASE_MESSAGE, "{exit}");
        assert_eq!(error["retryable"], false);
        assert_eq!(erase["content"][0]["text"], crate::interface_tools::EVER_ACCEPTED_ERASE_MESSAGE);
        let coord = registry.coord.lock().expect("coord lock");
        let after = coord.estate_for(&handle).expect("estate").drawer_by_id(&id).expect("read").expect("row");
        assert!(after.tombstoned_at.is_none(), "{exit}: the memory survives");
        assert_eq!(after.content, format!("accepted then {exit}"));
    }
}

/// The ever-accepted reject text reaches a v2 caller as gate_refused.
#[test]
fn ever_accepted_reject_is_gate_refused_with_the_k1_b_text() {
    use locus_kit::adjectives::Trust;
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::{CaptureFrame, MutationKind};
    use crate::estate_registry::EstateRegistry;
    use crate::v2::memory_mutations::{V2UpdateMemoryRequest, V2UpdateMutation};
    const NOW: i64 = 1_700_000_000_000_i64;
    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();
    let id = {
        let coord = registry.coord.lock().expect("coord lock");
        let d = coord.capture(&handle, CaptureFrame::new("accepted, then rejected", CaptureChannel::Typed,
            "default", LatticeAnchor::udc("000"), "test", "test-embed-v1"), NOW).expect("capture");
        coord.mutate_at(&handle, &d.id, MutationKind::CorrectTrust(Trust::Canonical), None, NOW).expect("trust");
        coord.mutate_at(&handle, &d.id, MutationKind::Accept, None, NOW).expect("accept");
        d.id
    };
    let memory_id = Uuid::parse_str(&id).expect("uuid");
    let reject = ever_accepted_call(&registry, MemoryMutationRequest::Update(V2UpdateMemoryRequest {
        memory_id, mutation: V2UpdateMutation::Reject, note: None, estate_id: None }), NOW + 100);
    let error = &reject["structuredContent"]["error"];
    assert_eq!(error["code"], "gate_refused", "{reject}");
    assert_eq!(error["message"], "reject failed: accepted memories are audit-grade and cannot be rejected or erased by an agent; supersede or withdraw it instead; only the estate owner can remove it; ask the owner rather than act for them");
    assert_eq!(error["retryable"], false);
}

/// A memory that was never accepted still erases with an agent
/// confirmation after a contest.
#[test]
fn never_accepted_erase_succeeds_after_a_contest() {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    use crate::estate_registry::EstateRegistry;
    use crate::v2::memory_mutations::{V2EraseMemoryRequest, V2UpdateMemoryRequest, V2UpdateMutation};
    const NOW: i64 = 1_700_000_000_000_i64;
    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();
    let id = {
        let coord = registry.coord.lock().expect("coord lock");
        coord.capture(&handle, CaptureFrame::new("never accepted", CaptureChannel::Typed, "default",
            LatticeAnchor::udc("000"), "test", "test-embed-v1"), NOW).expect("capture").id
    };
    let memory_id = Uuid::parse_str(&id).expect("uuid");
    ever_accepted_call(&registry, MemoryMutationRequest::Update(V2UpdateMemoryRequest {
        memory_id, mutation: V2UpdateMutation::Contest, note: None, estate_id: None }), NOW + 100);
    let erase = ever_accepted_call(&registry, MemoryMutationRequest::Erase(V2EraseMemoryRequest {
        memory_id, confirmation: true, reason: None, estate_id: None }), NOW + 200);
    assert_eq!(erase["structuredContent"]["data"]["outcome"], "tombstoned", "{erase}");
}
