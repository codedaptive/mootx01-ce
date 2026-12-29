// FederationRelayConformanceTests.swift — ConvergenceKitFederationTests
// Relay conformance suite for FederationRelay, the in-process reference implementation (spec §6.1).

import Testing
import Foundation
import SubstrateTypes
import ConvergenceKit
@testable import ConvergenceKitFederation

// MARK: - Core conformance — FederationRelay (reference)

@Suite("Relay conformance — FederationRelay (reference implementation)")
struct FederationRelayConformanceTests {

    @Test("core conformance checklist (spec §6.1)")
    func coreConformance() throws {
        let relay = FederationRelay()
        let recipient = LocalIdentity()
        let sender = LocalIdentity()
        // FederationRelay has no registration concept; drain for any key starts empty.
        try runCoreConformance(relay: relay, inboxKey: recipient.publicKey, senderIdentity: sender)
    }

    @Test("multiple recipients: envelopes route to correct inbox")
    func multipleRecipients() throws {
        let relay = FederationRelay()
        let aliceSender = LocalIdentity()
        let aliceInbox: Data = aliceSender.publicKey
        let bob = LocalIdentity()

        let envForAlice = try makeTestEnvelope(sender: aliceSender, hlcSeed: 100)
        let envForBob = try makeTestEnvelope(sender: aliceSender, hlcSeed: 200)

        try relay.send(to: aliceInbox, message: envForAlice)
        try relay.send(to: bob.publicKey, message: envForBob)

        let aliceReceived = relay.drain(for: aliceInbox)
        let bobReceived = relay.drain(for: bob.publicKey)

        #expect(aliceReceived.count == 1, "Alice should receive exactly one envelope")
        #expect(bobReceived.count == 1, "Bob should receive exactly one envelope")
        #expect(aliceReceived[0].hlc.physicalTime == 100, "Alice received wrong envelope")
        #expect(bobReceived[0].hlc.physicalTime == 200, "Bob received wrong envelope")
    }

    @Test("unknown recipient returns empty array")
    func unknownRecipientEmpty() throws {
        let relay = FederationRelay()
        let ghostKey = LocalIdentity().publicKey
        #expect(relay.drain(for: ghostKey).isEmpty, "drain for unknown key must be empty")
    }

    @Test("at-least-once: re-send same envelope does not lose delivery")
    func atLeastOnceResend() throws {
        let relay = FederationRelay()
        let recipient = LocalIdentity()
        let sender = LocalIdentity()
        let envelope = try makeTestEnvelope(sender: sender, hlcSeed: 12345)

        // Send twice — simulates durable-outbox retry.
        // FederationRelay stores both (no dedup at relay level; engine LWW handles it).
        try relay.send(to: recipient.publicKey, message: envelope)
        try relay.send(to: recipient.publicKey, message: envelope)

        let received = relay.drain(for: recipient.publicKey)
        // Engine-level idempotency (LWW gate) handles duplicates; both arrived.
        #expect(received.count >= 1, "at least one delivery must succeed")
    }
}
