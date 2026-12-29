// FederationPairingTests: pull rejects envelopes from unpaired or spoofed senders.

import Testing
import Foundation
import SubstrateTypes
import ConvergenceKit
@testable import ConvergenceKitFederation
import PersistenceKit

extension FederationPairingTests {
    /// Pull rejects a valid self-signed envelope from an engine that is NOT
    /// a paired peer. A valid signature alone does not prove pairing
    /// authorization; the sender must be in the paired peer list.
    @Test("pull rejects signed envelope from sender that is not a paired peer")
    func pullRejectsSignedEnvelopeFromUnpairedSender() async throws {
        let storageVictim = try await makeStorage()
        let storageTrusted = try await makeStorage()
        let relay = FederationRelay()
        let engineVictim = FederationSyncEngine(relay: relay)
        let engineTrusted = FederationSyncEngine(relay: relay)
        // Attacker identity — NOT paired with victim.
        let attackerIdentity = LocalIdentity()

        let manifest = makeManifest()
        try await engineVictim.enable(manifest: manifest, storage: storageVictim)
        try await engineTrusted.enable(manifest: manifest, storage: storageTrusted)

        let family = HyperplaneFamilySpec(seed: 0xDEADC0DE)
        try await engineVictim.pair(with: engineTrusted, family: family)
        // Attacker is NOT paired with victim.

        // Build a valid self-signed envelope from the attacker's identity.
        let victimPubKey = await engineVictim.identity.publicKey
        let fakeBatch = try JSONEncoder().encode([String]())  // empty-array JSON
        let batchHLC = PackedHLC(HLC(physicalTime: 1000, logicalCount: 1, nodeID: 0))
        let signingBytes = envelopeSigningBytes(
            senderPublicKey: attackerIdentity.publicKey,
            payloadKind: .syncRecordBatch,
            payload: fakeBatch,
            hlc: batchHLC
        )
        let signature = try attackerIdentity.sign(signingBytes)
        let envelope = SignedEnvelope(
            senderPublicKey: attackerIdentity.publicKey,
            payloadKind: .syncRecordBatch,
            payload: fakeBatch,
            signature: signature,
            hlc: batchHLC
        )

        // Inject the attacker's envelope into the victim's relay inbox, as a broadcast
        // relay would deliver it without pairing checks. `try` is required by the Relay protocol.
        try relay.send(to: victimPubKey, message: envelope)

        let receipt = try await engineVictim.pull()
        #expect(receipt.pulled == 0, "unpaired sender must not inject records")
        #expect(receipt.conflicts == 1, "rejected envelope must be counted as conflict")

        try await engineVictim.disable()
        try await engineTrusted.disable()
    }

    /// Security gate: an attacker sets senderPublicKey to a registered peer's key but
    /// signs the canonical bytes with its own key. The canonical signing bytes include
    /// the sender key, so the signature does not verify against the registered key and
    /// the envelope is rejected. This proves pull() verifies with the registry-sourced key,
    /// not the envelope's claimed senderPublicKey.
    @Test("pull rejects envelope spoofing registered peer key but signed by attacker key")
    func pullRejectsEnvelopeWithSpoofedSenderKeyAndAttackerSignature() async throws {
        let storageVictim = try await makeStorage()
        let storageTrusted = try await makeStorage()
        let relay = FederationRelay()
        let engineVictim = FederationSyncEngine(relay: relay)
        let engineTrusted = FederationSyncEngine(relay: relay)
        // Attacker identity — NOT paired with victim.
        let attackerIdentity = LocalIdentity()

        let manifest = makeManifest()
        try await engineVictim.enable(manifest: manifest, storage: storageVictim)
        try await engineTrusted.enable(manifest: manifest, storage: storageTrusted)

        let family = HyperplaneFamilySpec(seed: 0xDEADC0DE)
        try await engineVictim.pair(with: engineTrusted, family: family)
        // Attacker is NOT paired with victim.

        let victimPubKey = await engineVictim.identity.publicKey
        // The registered peer's public key: victim knows this from pairing.
        let registeredPeerKey = await engineTrusted.identity.publicKey

        // The attacker builds signing bytes with its own key and signs them with its own
        // private key. The envelope's senderPublicKey claims the registered peer's key.
        // pull() recomputes the bytes with the registered key, so the signature fails.
        let fakeBatch = try JSONEncoder().encode([String]())
        let batchHLC = PackedHLC(HLC(physicalTime: 2000, logicalCount: 1, nodeID: 0))
        // Signing bytes use the ATTACKER's key, not the registered peer's key.
        let attackerSigningBytes = envelopeSigningBytes(
            senderPublicKey: attackerIdentity.publicKey,
            payloadKind: .syncRecordBatch,
            payload: fakeBatch,
            hlc: batchHLC
        )
        let attackerSignature = try attackerIdentity.sign(attackerSigningBytes)
        // Envelope claims to be from the registered peer but carries the
        // attacker's signature (produced over attacker-key signing bytes).
        let forgedEnvelope = SignedEnvelope(
            senderPublicKey: registeredPeerKey,      // spoof: claims registered peer's key
            payloadKind: .syncRecordBatch,
            payload: fakeBatch,
            signature: attackerSignature,            // signed by attacker using attacker's key bytes
            hlc: batchHLC
        )

        // Inject into the victim's inbox. senderPublicKey matches a registered peer, so the
        // pairing-registry check passes. Only signature verification against the registered
        // key catches this. `try` is required by the Relay protocol.
        try relay.send(to: victimPubKey, message: forgedEnvelope)

        let receipt = try await engineVictim.pull()
        #expect(receipt.pulled == 0, "forged sender key claim must not apply records")
        #expect(receipt.conflicts == 1, "rejected envelope must be counted as conflict")

        try await engineVictim.disable()
        try await engineTrusted.disable()
    }
}
