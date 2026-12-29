// codechi:test zit
use std::sync::Arc;
use convergence_kit::{
    envelope_signing_bytes, FederationRelay, FederationSyncEngine, LocalIdentity, PackedHLC,
    PayloadKind, Relay, SignedEnvelope, SyncEngine,
};

use super::support::{make_storage, sample_manifest, sample_record};

/// Pull rejects a valid self-signed envelope from an engine that is NOT
/// a paired peer. A valid signature alone does not prove pairing
/// authorization; the sender must be in the paired peer list.
#[test]
fn pull_rejects_signed_envelope_from_unpaired_sender() {
    let relay = Arc::new(FederationRelay::new());
    let id_victim = Arc::new(LocalIdentity::generate());
    let id_trusted = Arc::new(LocalIdentity::generate());
    let id_attacker = Arc::new(LocalIdentity::generate());
    let mut victim = FederationSyncEngine::new(id_victim, relay.clone());
    let mut trusted = FederationSyncEngine::new(id_trusted, relay.clone());
    let mut attacker = FederationSyncEngine::new(id_attacker.clone(), relay.clone());

    victim.enable(sample_manifest(), make_storage()).unwrap();
    trusted.enable(sample_manifest(), make_storage()).unwrap();
    attacker.enable(sample_manifest(), make_storage()).unwrap();

    // Victim is paired with trusted, not with attacker.
    let family = convergence_kit::HyperplaneFamilySpec::new(42);
    victim.pair(&trusted, family.clone()).unwrap();
    trusted.pair(&victim, family).unwrap();

    // Craft a valid self-signed envelope from the attacker identity.
    let payload_bytes = serde_json::to_vec(&vec![sample_record()]).unwrap();
    let batch_hlc = PackedHLC { physical_time: 1000, logical_count: 1, node_id: 0 };
    let attacker_pk = id_attacker.public_key_bytes();
    let signing_bytes = envelope_signing_bytes(
        &attacker_pk,
        PayloadKind::SyncRecordBatch,
        &payload_bytes,
        &batch_hlc,
    );
    let envelope = SignedEnvelope {
        sender_public_key: attacker_pk,
        payload_kind: PayloadKind::SyncRecordBatch,
        payload: payload_bytes,
        signature: id_attacker.sign(&signing_bytes),
        hlc: batch_hlc,
    };

    // Inject via broadcast so it lands in victim's inbox even without pairing.
    relay.broadcast(attacker.peer_identity(), envelope);

    let receipt = victim.pull().unwrap();
    assert_eq!(receipt.pulled, 0, "unpaired sender must not inject records");
    assert_eq!(receipt.conflicts, 1, "rejected envelope counted as conflict");
}

#[test]
fn pull_rejects_kit_mismatch() {
    let relay = Arc::new(FederationRelay::new());
    let id_a = Arc::new(LocalIdentity::generate());
    let id_b = Arc::new(LocalIdentity::generate());
    let mut engine_a = FederationSyncEngine::new(id_a, relay.clone());
    let mut engine_b = FederationSyncEngine::new(id_b, relay.clone());

    engine_a.enable(sample_manifest(), make_storage()).unwrap();
    // B has a different kit id.
    let mut alt_manifest = sample_manifest();
    alt_manifest.kit_id = "different-kit".to_string();
    engine_b.enable(alt_manifest, make_storage()).unwrap();

    let family = convergence_kit::HyperplaneFamilySpec::new(42);
    engine_a.pair(&engine_b, family.clone()).unwrap();
    engine_b.pair(&engine_a, family).unwrap();

    engine_a.enqueue(sample_record()).unwrap();
    engine_a.push().unwrap();

    let receipt = engine_b.pull().unwrap();
    assert_eq!(receipt.pulled, 0);
    assert_eq!(receipt.conflicts, 1);
}

#[test]
fn pull_rejects_schema_mismatch() {
    let relay = Arc::new(FederationRelay::new());
    let id_a = Arc::new(LocalIdentity::generate());
    let id_b = Arc::new(LocalIdentity::generate());
    let mut engine_a = FederationSyncEngine::new(id_a, relay.clone());
    let mut engine_b = FederationSyncEngine::new(id_b, relay.clone());

    engine_a.enable(sample_manifest(), make_storage()).unwrap();
    let mut alt_manifest = sample_manifest();
    alt_manifest.schema_version = 99;
    engine_b.enable(alt_manifest, make_storage()).unwrap();

    let family = convergence_kit::HyperplaneFamilySpec::new(42);
    engine_a.pair(&engine_b, family.clone()).unwrap();
    engine_b.pair(&engine_a, family).unwrap();

    engine_a.enqueue(sample_record()).unwrap();
    engine_a.push().unwrap();

    let receipt = engine_b.pull().unwrap();
    assert_eq!(receipt.pulled, 0);
    assert_eq!(receipt.conflicts, 1);
}

#[test]
fn pull_rejects_tampered_signature() {
    // Tamper test: a peer with a valid keypair pushes; a third
    // party intercepts the envelope, swaps the sender key, and
    // re-broadcasts. The receiver must reject because the canonical
    // signing bytes include the sender_public_key — a mismatch
    // between the claimed key and the key that actually signed fails
    // verification.
    let relay = Arc::new(FederationRelay::new());
    let id_a = Arc::new(LocalIdentity::generate());
    let id_b = Arc::new(LocalIdentity::generate());
    let mut engine_a = FederationSyncEngine::new(id_a.clone(), relay.clone());
    let mut engine_b = FederationSyncEngine::new(id_b.clone(), relay.clone());

    engine_a.enable(sample_manifest(), make_storage()).unwrap();
    engine_b.enable(sample_manifest(), make_storage()).unwrap();

    // Build a well-formed envelope signed by id_a, then swap the sender
    // key to id_b's key. The signature is now invalid for the claimed
    // sender (id_b), so engine_b must reject.
    let record = sample_record();
    let payload_bytes = serde_json::to_vec(&vec![record]).unwrap();
    let batch_hlc = PackedHLC { physical_time: 1000, logical_count: 1, node_id: 0 };
    let pk_a = id_a.public_key_bytes();
    let signing_bytes = envelope_signing_bytes(
        &pk_a,
        PayloadKind::SyncRecordBatch,
        &payload_bytes,
        &batch_hlc,
    );
    // Signature produced by id_a's key over canonical bytes with id_a's pubkey.
    let good_sig = id_a.sign(&signing_bytes);

    // Forge: claim id_b's sender key while keeping id_a's signature.
    // The canonical bytes computed by engine_b at verify-time will include
    // id_b's pubkey, not id_a's, so the signature won't verify.
    let forged_envelope = SignedEnvelope {
        sender_public_key: id_b.public_key_bytes(),
        payload_kind: PayloadKind::SyncRecordBatch,
        payload: payload_bytes.clone(),
        signature: good_sig,
        hlc: batch_hlc,
    };

    let sentinel = convergence_kit::PeerIdentity::new([0u8; 32]);
    relay.broadcast(&sentinel, forged_envelope);

    let receipt = engine_b.pull().unwrap();
    assert_eq!(receipt.pulled, 0);
    assert_eq!(receipt.conflicts, 1);
}

// MARK: - Spoofed-sender security gate tests
//
// Attack: attacker crafts signing bytes using ATTACKER'S own public key,
// signs with the attacker's private key, but sets `sender_public_key` in the
// envelope header to the REGISTERED peer's key. When pull() verifies against
// the registry-sourced key, it recomputes signing bytes with the
// registered key — those bytes differ from what the attacker signed, so the
// signature fails verification and the envelope is rejected.
//
// Both the negative case (spoofing rejected) and the positive case
// (correctly-paired envelope ingested) are required to prove that the
// verification path does not block legitimate traffic.

/// Negative case: attacker signs with their own key but claims the
/// registered peer's key as the sender. The receiver must reject.
#[test]
fn pull_rejects_envelope_with_spoofed_sender_key_and_attacker_signature() {
    let relay = Arc::new(FederationRelay::new());
    let id_victim  = Arc::new(LocalIdentity::generate());
    let id_trusted = Arc::new(LocalIdentity::generate());
    // Attacker is a bare identity — no engine, not registered on the relay.
    let attacker = LocalIdentity::generate();

    let mut victim  = FederationSyncEngine::new(id_victim.clone(),  relay.clone());
    let mut trusted = FederationSyncEngine::new(id_trusted.clone(), relay.clone());

    victim.enable(sample_manifest(), make_storage()).unwrap();
    trusted.enable(sample_manifest(), make_storage()).unwrap();

    // Victim is paired with trusted, not with attacker.
    let family = convergence_kit::HyperplaneFamilySpec::new(0xDEADC0DE);
    victim.pair(&trusted, family.clone()).unwrap();
    trusted.pair(&victim, family).unwrap();

    let trusted_pk  = id_trusted.public_key_bytes();
    let attacker_pk = attacker.public_key_bytes();

    // Forge: signing bytes use the ATTACKER's key; envelope claims trusted's key.
    let payload_bytes = serde_json::to_vec(&vec![sample_record()]).unwrap();
    let batch_hlc = PackedHLC { physical_time: 2000, logical_count: 1, node_id: 0 };
    let attacker_signing_bytes = envelope_signing_bytes(
        &attacker_pk,               // ATTACKER's key in canonical signing bytes
        PayloadKind::SyncRecordBatch,
        &payload_bytes,
        &batch_hlc,
    );
    let attacker_signature = attacker.sign(&attacker_signing_bytes);

    let forged_envelope = SignedEnvelope {
        sender_public_key: trusted_pk,          // spoof: claim registered peer's key
        payload_kind: PayloadKind::SyncRecordBatch,
        payload: payload_bytes,
        signature: attacker_signature,          // signed using attacker's key, not trusted's
        hlc: batch_hlc,
    };

    // Broadcast from a sentinel so the forged envelope lands in victim's relay
    // inbox. Because sender_public_key matches a registered peer, the
    // pairing-registry lookup passes — only signature verification (using the
    // registry-sourced key) catches the mismatch and rejects.
    let sentinel = convergence_kit::PeerIdentity::new([0u8; 32]);
    relay.broadcast(&sentinel, forged_envelope);

    let receipt = victim.pull().unwrap();
    assert_eq!(receipt.pulled, 0, "forged sender key claim must not apply records");
    assert_eq!(receipt.conflicts, 1, "rejected envelope must be counted as conflict");
}

/// Positive case: a correctly-signed envelope from a registered peer must
/// still be ingested. Proves the registry-key verification path does not
/// block legitimate traffic.
#[test]
fn pull_accepts_paired_envelope_and_ingests_record() {
    let relay = Arc::new(FederationRelay::new());
    let id_a = Arc::new(LocalIdentity::generate());
    let id_b = Arc::new(LocalIdentity::generate());
    let mut engine_a = FederationSyncEngine::new(id_a, relay.clone());
    let mut engine_b = FederationSyncEngine::new(id_b, relay.clone());

    engine_a.enable(sample_manifest(), make_storage()).unwrap();
    engine_b.enable(sample_manifest(), make_storage()).unwrap();

    // Symmetric pairing is required for push to deliver envelopes.
    let family = convergence_kit::HyperplaneFamilySpec::new(0xFED_CAFE);
    engine_a.pair(&engine_b, family.clone()).unwrap();
    engine_b.pair(&engine_a, family).unwrap();

    engine_a.enqueue(sample_record()).unwrap();
    let push = engine_a.push().unwrap();
    assert_eq!(push.pushed, 1, "push must send one record when paired");

    let pull = engine_b.pull().unwrap();
    assert_eq!(pull.pulled, 1, "correctly-signed paired envelope must be ingested");
    assert_eq!(pull.conflicts, 0, "no conflicts on a legitimate paired envelope");
}
