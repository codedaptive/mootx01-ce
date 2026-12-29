// RelayConformanceTests.swift — ConvergenceKitFederationTests
//
// Shared relay conformance body (spec §6).
//
// Holds `runCoreConformance`, the spec §6 checklist rows common to every relay.
// The three suites that run it live beside this file:
//   1. FederationRelayConformanceTests.swift — FederationRelay, the in-process reference (§6.1)
//   2. HostedRelayConformanceTests.swift     — HostedRelay against FakeRelayHTTPTransport (§6.2)
//   3. LANRelayConformanceTests.swift        — LANRelay against FakeLANRelayTransport (§6.3)
//
// Spec reference: docs/reference/FEDERATION_SYNCSERVER_WIRE_PROTOCOL.md
// INTERFACE reference: CONVERGENCEKIT_INTERFACE.md §2 and §7 (Relay)
//
// DESIGN: The core conformance rows run against all three relays via this shared
// function. Each relay's own rows (for HostedRelay: HTTP status mapping, protocol
// version header, 409 dedup at the HTTP layer, unregistered 404→peerUnreachable)
// are in that relay's suite.

import Testing
import Foundation
import SubstrateTypes
import ConvergenceKit
@testable import ConvergenceKitFederation

// MARK: - Shared conformance function (spec §6 rows common to all three relays)

/// Run the core relay conformance checklist against any Relay implementation.
///
/// - Parameters:
///   - relay: The relay under test.
///   - inboxKey: The recipient public key whose inbox is being tested.
///     For HostedRelay, `register(publicKey: inboxKey)` must be called before this.
///   - senderIdentity: The sender's local identity (used to sign test envelopes).
func runCoreConformance(
    relay: some Relay,
    inboxKey: Data,
    senderIdentity: LocalIdentity
) throws {
    // ── Row 1: Empty inbox before any send ──────────────────────────────────
    // spec §6.1 "drain of unknown recipient returns empty array"
    let beforeSend = relay.drain(for: inboxKey)
    #expect(beforeSend.isEmpty, "inbox must be empty before any send")

    // ── Row 2: Send routes to recipient inbox ────────────────────────────────
    // spec §6.1 "send delivers envelope to recipient inbox"
    let envelope = try makeTestEnvelope(sender: senderIdentity)
    try relay.send(to: inboxKey, message: envelope)

    // ── Row 3: Drain delivers the envelope ───────────────────────────────────
    // spec §6.1 "drain clears and returns all pending envelopes for recipient"
    let received = relay.drain(for: inboxKey)
    #expect(received.count == 1, "drain must return the sent envelope")

    // ── Row 4: Envelope fidelity (byte-round-trip) ───────────────────────────
    // spec §6.2 "Signature canonical bytes match: envelopeSigningBytes byte-identical"
    // We verify the payload survived intact through send → drain.
    guard let first = received.first else {
        Issue.record("no envelope received after send")
        return
    }
    #expect(first.senderPublicKey == envelope.senderPublicKey,
            "senderPublicKey must survive the relay round-trip")
    #expect(first.payloadKind == envelope.payloadKind,
            "payloadKind must survive the relay round-trip")
    #expect(first.payload == envelope.payload,
            "payload bytes must be byte-identical after relay round-trip")
    #expect(first.signature == envelope.signature,
            "signature must survive the relay round-trip")
    #expect(first.hlc.physicalTime == envelope.hlc.physicalTime,
            "HLC physicalTime must survive the relay round-trip")
    #expect(first.hlc.logicalCount == envelope.hlc.logicalCount,
            "HLC logicalCount must survive the relay round-trip")
    #expect(first.hlc.nodeID == envelope.hlc.nodeID,
            "HLC nodeID must survive the relay round-trip")

    // Verify signature verifies against the original signing bytes.
    let signingBytes = envelopeSigningBytes(
        senderPublicKey: first.senderPublicKey,
        payloadKind: first.payloadKind,
        payload: first.payload,
        hlc: first.hlc
    )
    #expect(FederationSignature.verify(first.signature, of: signingBytes, by: senderIdentity.publicKey),
            "relayed envelope signature must verify against sender's public key")

    // ── Row 5: Second drain is empty (idempotency from caller perspective) ────
    // FederationRelay: inboxes[key] was cleared.
    // HostedRelay: cursor advanced past all seqnos; server returns empty next poll.
    let secondDrain = relay.drain(for: inboxKey)
    #expect(secondDrain.isEmpty, "second drain must return empty (cursor/cleared)")

    // ── Row 6: Unregistered sender key — no special error (relay is dumb) ────
    // The RELAY protocol does NOT authenticate senders at the transport layer.
    // An envelope from an unknown key is accepted by the relay and rejected by
    // the ENGINE's pull() guard. The relay.send call must not throw here.
    // (The engine-level security is tested in FederationPairingTests+EnvelopeAuthentication.swift, in the pull rejection tests.)
    let unknownSender = LocalIdentity()
    let unknownEnvelope = try makeTestEnvelope(sender: unknownSender, hlcSeed: 2_000_000_000)
    try relay.send(to: inboxKey, message: unknownEnvelope)
    let unknownReceived = relay.drain(for: inboxKey)
    #expect(unknownReceived.count == 1,
            "relay must accept and deliver envelope from unregistered sender (dumb relay)")
}
