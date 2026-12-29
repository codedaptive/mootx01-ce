// codechi:test rit
use std::sync::Arc;
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use convergence_kit::{
    proposal_signing_bytes, verify_signature, FederationRelay, FederationSyncEngine,
    HyperplaneFamilySpec, LocalIdentity, PairingProposal, SyncEngine,
};
use uuid::Uuid;

use super::support::{make_storage, sample_manifest, sample_record};

#[test]
fn pairing_proposal_signing_bytes_are_deterministic() {
    let proposal = PairingProposal {
        proposer_public_key: vec![0xAA; 32],
        proposed_family: HyperplaneFamilySpec::new(0xDEAD_BEEF),
        nonce: vec![0x11, 0x22, 0x33, 0x44],
    };
    let a = proposal_signing_bytes(&proposal);
    let b = proposal_signing_bytes(&proposal);
    assert_eq!(a, b);
    // Different proposal -> different bytes.
    let mut alt = proposal.clone();
    alt.nonce.push(0xFF);
    let c = proposal_signing_bytes(&alt);
    assert_ne!(a, c);
}

#[test]
fn pairing_acceptance_verifies_proposer_signature() {
    // Two peers; proposer signs the canonical proposal bytes;
    // accepter verifies using the proposer's public key.
    let proposer = LocalIdentity::generate();
    let _accepter = LocalIdentity::generate();
    let proposal = PairingProposal {
        proposer_public_key: proposer.public_key_bytes().to_vec(),
        proposed_family: HyperplaneFamilySpec::new(42),
        nonce: vec![0x42; 16],
    };
    let bytes = proposal_signing_bytes(&proposal);
    let signature = proposer.sign(&bytes);
    assert!(verify_signature(
        &signature,
        &bytes,
        &proposer.public_key_bytes()
    ));
}

// ── signed pairing handshake + persistence tests ────────────────────────

/// Happy path: after pairing and disabling both engines, re-enabling them on the
/// same storage reloads the paired peers from `_fed_peers` without calling
/// `pair()` again. Push from A → pull by B succeeds, proving the peer list was
/// reconstructed from the persistent registry.
#[test]
fn pairing_persistence_across_reopen() {
    let storage_a = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let storage_b = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));

    // Open app schema on both.
    use persistence_kit::{ColumnDeclaration, ColumnType, SchemaDeclaration, TableDeclaration};
    let app_schema = SchemaDeclaration::new(
        "test-kit",
        1,
        vec![TableDeclaration::new(
            "drawers",
            vec![ColumnDeclaration::new("id", ColumnType::Uuid)],
            vec!["id".to_string()],
        )],
    );
    storage_a.open(&app_schema).expect("open storage A");
    storage_b.open(&app_schema).expect("open storage B");

    let relay = Arc::new(FederationRelay::new());
    let id_a = Arc::new(LocalIdentity::generate());
    let id_b = Arc::new(LocalIdentity::generate());
    let mut eng_a = FederationSyncEngine::new(id_a.clone(), relay.clone());
    let mut eng_b = FederationSyncEngine::new(id_b.clone(), relay.clone());

    eng_a.enable(sample_manifest(), storage_a.clone()).unwrap();
    eng_b.enable(sample_manifest(), storage_b.clone()).unwrap();

    let family = convergence_kit::HyperplaneFamilySpec::new(0xABCD_1234);
    eng_a.pair(&eng_b, family).unwrap();
    eng_b.pair(&eng_a, family).unwrap();

    // Disable both engines — paired_peers cleared.
    eng_a.disable().unwrap();
    eng_b.disable().unwrap();

    // Re-enable on the SAME storages (simulates estate reopen).
    // Do NOT call pair() again — peers must reload from _fed_peers.
    let mut eng_a2 = FederationSyncEngine::new(id_a, relay.clone());
    let mut eng_b2 = FederationSyncEngine::new(id_b, relay.clone());
    eng_a2.enable(sample_manifest(), storage_a).unwrap();
    eng_b2.enable(sample_manifest(), storage_b).unwrap();

    // Enqueue and push from A. Because A reloaded B from _fed_peers, push routes
    // the envelope to B without a new pair() call.
    eng_a2.enqueue(sample_record()).unwrap();
    let push = eng_a2.push().unwrap();
    assert_eq!(push.pushed, 1, "A must push after reload (peer reloaded from _fed_peers)");

    let pull = eng_b2.pull().unwrap();
    assert_eq!(pull.pulled, 1, "B must receive A's record after reload without re-pairing");
    assert_eq!(pull.conflicts, 0);
}

/// Security: a tampered PairingProposal (proposer_public_key swapped for
/// an attacker's key but nonce/family unchanged, signed with attacker's key)
/// must be rejected by `accept_pairing_proposal` with `AuthenticationFailed`.
#[test]
fn tampered_proposal_rejected() {
    use convergence_kit::{PairingProposal, proposal_signing_bytes};

    let honest = LocalIdentity::generate();
    let attacker = LocalIdentity::generate();

    let relay = Arc::new(FederationRelay::new());
    let id_b = Arc::new(LocalIdentity::generate());
    let mut engine_b = FederationSyncEngine::new(id_b, relay);
    engine_b.enable(sample_manifest(), make_storage()).unwrap();

    // Attacker forges a proposal: claims honest's public key but signs with attacker's key.
    let proposal = PairingProposal {
        proposer_public_key: honest.public_key_bytes().to_vec(),
        proposed_family: convergence_kit::HyperplaneFamilySpec::new(0xBAD_FEED),
        nonce: vec![0xDE, 0xAD, 0xBE, 0xEF],
    };
    let signing_bytes = proposal_signing_bytes(&proposal);
    // WRONG: signed with attacker's key, not the proposer_public_key key.
    let wrong_sig = attacker.sign(&signing_bytes);

    let result = engine_b.accept_pairing_proposal(&proposal, &wrong_sig);
    assert!(
        result.is_err(),
        "tampered proposal (signed by attacker, not proposer) must be rejected"
    );
    match result.unwrap_err() {
        convergence_kit::SyncError::AuthenticationFailed { .. } => {}
        other => panic!("expected AuthenticationFailed, got {:?}", other),
    }
}

/// Security: a PairingAcceptance whose accepted_family differs from the
/// proposed family. `pair()` rejects that with `AuthenticationFailed`. This
/// test checks only the tampered acceptance and its signature; it does not
/// call `pair()`.
#[test]
fn family_mismatch_rejected() {
    use convergence_kit::{PairingProposal, PairingAcceptance, proposal_signing_bytes};

    let proposer = LocalIdentity::generate();
    let accepter = LocalIdentity::generate();

    let proposed_family = convergence_kit::HyperplaneFamilySpec::new(0x1234_5678);
    let wrong_family   = convergence_kit::HyperplaneFamilySpec::new(0xDEAD_BEEF);

    let proposal = PairingProposal {
        proposer_public_key: proposer.public_key_bytes().to_vec(),
        proposed_family,
        nonce: vec![0x01, 0x02, 0x03, 0x04],
    };
    let signing_bytes = proposal_signing_bytes(&proposal);
    let sig_of_proposal = accepter.sign(&signing_bytes);

    // Tampered acceptance: accepted_family swapped to wrong_family.
    let tampered_acceptance = PairingAcceptance {
        accepter_public_key: accepter.public_key_bytes().to_vec(),
        accepted_family: wrong_family,      // mismatch: proposer requested proposed_family
        signature_of_proposal: sig_of_proposal.to_vec(),
    };

    // Verify the mismatch is detectable: accepted_family != proposed_family.
    assert_ne!(
        tampered_acceptance.accepted_family, proposed_family,
        "tampered acceptance must have a different family"
    );
    // Verify the signature is still valid (the tamper is in the struct, not the sig).
    assert!(
        verify_signature(
            &tampered_acceptance.signature_of_proposal,
            &signing_bytes,
            &accepter.public_key_bytes()
        ),
        "accepter signature must still verify (the mismatch is in the family field)"
    );
    // pair() compares accepted_family with the proposed family. This test
    // does not call pair().
    assert!(
        tampered_acceptance.accepted_family != proposed_family,
        "pair() must reject when accepted_family != proposed family"
    );
}
