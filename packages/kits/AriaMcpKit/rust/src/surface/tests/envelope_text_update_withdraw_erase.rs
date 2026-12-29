// codechi:test rit
//! `content[0].text` parity gates for update, withdraw and erase.

use crate::surface::*;
use super::support::*;

// ── content[0].text parity gates ──────────────────────────────────────────
//
// One test per mutation string. Each asserts that content[0].text is
// byte-equal to the Swift wire text.

/// Parity gate: moot_update_memory content[0].text.
#[test]
fn mutation_envelope_text_update() {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::{V2UpdateMemoryRequest, V2UpdateMutation};
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    const NOW: i64 = 1_700_000_000_000_i64;
    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();

    let drawer_id = {
        let coord = registry.coord.lock().expect("coord lock");
        coord.capture(&handle, CaptureFrame::new(
            "text-gate-update", CaptureChannel::Typed, "default",
            LatticeAnchor::udc("000"), "test", "test-embed-v1",
        ), NOW).expect("capture").id.clone()
    };
    let drawer_uuid = Uuid::parse_str(&drawer_id).expect("uuid");
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    let response = run_typed_mutation(
        MemoryMutationRequest::Update(V2UpdateMemoryRequest {
            memory_id: drawer_uuid, mutation: V2UpdateMutation::Confirm,
            note: None, estate_id: None,
        }),
        &registry, &meta, NOW + 100, EstatePosture::Live,
        &ledger, &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
    ).expect("update must succeed");

    assert_eq!(
        response["content"][0]["text"].as_str().unwrap_or(""),
        "Updated memory.",
        "content[0].text must match Swift (moot_update_memory); got {:?}",
        response["content"][0]["text"]
    );
}

/// Parity gate: moot_withdraw_memory content[0].text.
#[test]
fn mutation_envelope_text_withdraw() {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::V2WithdrawMemoryRequest;
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    const NOW: i64 = 1_700_000_000_000_i64;
    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();

    let drawer_id = {
        let coord = registry.coord.lock().expect("coord lock");
        coord.capture(&handle, CaptureFrame::new(
            "text-gate-withdraw", CaptureChannel::Typed, "default",
            LatticeAnchor::udc("000"), "test", "test-embed-v1",
        ), NOW).expect("capture").id.clone()
    };
    let drawer_uuid = Uuid::parse_str(&drawer_id).expect("uuid");
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    let response = run_typed_mutation(
        MemoryMutationRequest::Withdraw(V2WithdrawMemoryRequest {
            memory_id: drawer_uuid, reason: None, estate_id: None,
        }),
        &registry, &meta, NOW + 100, EstatePosture::Live,
        &ledger, &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
    ).expect("withdraw must succeed");

    assert_eq!(
        response["content"][0]["text"].as_str().unwrap_or(""),
        "Withdrew memory.",
        "content[0].text must match Swift (moot_withdraw_memory); got {:?}",
        response["content"][0]["text"]
    );
}

/// Parity gate: moot_erase_memory content[0].text, full erase path.
#[test]
fn mutation_envelope_text_erase_full() {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::V2EraseMemoryRequest;
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    const NOW: i64 = 1_700_000_000_000_i64;
    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();

    let drawer_id = {
        let coord = registry.coord.lock().expect("coord lock");
        coord.capture(&handle, CaptureFrame::new(
            "text-gate-erase-full", CaptureChannel::Typed, "default",
            LatticeAnchor::udc("000"), "test", "test-embed-v1",
        ), NOW).expect("capture").id.clone()
    };
    let drawer_uuid = Uuid::parse_str(&drawer_id).expect("uuid");
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    let response = run_typed_mutation(
        MemoryMutationRequest::Erase(V2EraseMemoryRequest {
            memory_id: drawer_uuid, confirmation: true, reason: None, estate_id: None,
        }),
        &registry, &meta, NOW + 100, EstatePosture::Live,
        &ledger, &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
    ).expect("erase must succeed");

    assert_eq!(
        response["content"][0]["text"].as_str().unwrap_or(""),
        "Tombstoned memory.",
        "content[0].text must match Swift (moot_erase_memory full); got {:?}",
        response["content"][0]["text"]
    );
}

/// Parity gate: moot_erase_memory content[0].text, partial erase path.
///
/// Setup mirrors execute_memory_mutation_emits_tombstoned_partially_for_emission_path:
/// D1 (accepted, audit-gate-blocked) + D2 (active sibling) → tombstoning D2 yields
/// TombstonedPartially with 1 refused sibling.
#[test]
fn mutation_envelope_text_erase_partial() {
    use locus_kit::adjectives::Trust;
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::{CaptureFrame, MutationKind};
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::V2EraseMemoryRequest;
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    const NOW: i64 = 1_700_000_000_000_i64;
    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();

    // D1 is accepted (S-3 refuses its tombstone); D2 is an active sibling.
    // Tombstoning D2 yields TombstonedPartially with 1 refused sibling (D1).
    let d2_id = {
        let coord = registry.coord.lock().expect("coord lock");
        let d1 = coord.capture(&handle, CaptureFrame::new(
            "text-gate-partial-anchor", CaptureChannel::Typed, "default",
            LatticeAnchor::udc("000"), "test", "test-embed-v1",
        ), NOW).expect("capture d1");
        coord.mutate_at(&handle, &d1.id, MutationKind::CorrectTrust(Trust::Canonical), None, NOW)
            .expect("correct trust");
        coord.mutate_at(&handle, &d1.id, MutationKind::Accept, None, NOW).expect("accept d1");

        let mut d2_frame = CaptureFrame::new(
            "text-gate-partial-sibling", CaptureChannel::Typed, "default",
            LatticeAnchor::udc("000"), "test", "test-embed-v1",
        );
        d2_frame.lineage_id = Some(d1.lineage_id);
        coord.capture(&handle, d2_frame, NOW + 100).expect("capture d2").id.clone()
    };

    let d2_uuid = Uuid::parse_str(&d2_id).expect("uuid");
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    let response = run_typed_mutation(
        MemoryMutationRequest::Erase(V2EraseMemoryRequest {
            memory_id: d2_uuid, confirmation: true, reason: None, estate_id: None,
        }),
        &registry, &meta, NOW + 200, EstatePosture::Live,
        &ledger, &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
    ).expect("partial erase must succeed");

    assert_eq!(
        response["content"][0]["text"].as_str().unwrap_or(""),
        "Partially tombstoned memory; 1 sibling(s) kept: ever accepted, an id that is not a UUID, or refused by the audit gate.",
        "content[0].text must match Swift (moot_erase_memory partial); got {:?}",
        response["content"][0]["text"]
    );
}
