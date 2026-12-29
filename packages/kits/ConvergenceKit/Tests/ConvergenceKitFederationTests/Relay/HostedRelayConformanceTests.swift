// HostedRelayConformanceTests.swift — ConvergenceKitFederationTests
// Relay conformance suite for HostedRelay against FakeRelayHTTPTransport (spec §6.2), with its HTTP-only rows.
// Over 150 lines: one suite type; its HTTP rows share the suite's private relay factory and fixture URL.

import Testing
import Foundation
import SubstrateTypes
import ConvergenceKit
@testable import ConvergenceKitFederation

// MARK: - Core conformance — HostedRelay via fake server (§6.2)

@Suite("Relay conformance — HostedRelay (via FakeRelayHTTPTransport, spec §6.2)")
struct HostedRelayConformanceTests {

    private static let testBaseURL = URL(string: "https://relay.test")!
    private static let testBearerToken = "test-bearer-token"

    // Convenience: make a fresh (relay, transport) pair with recipient registered.
    private func makeRelay(recipientKey: Data) throws -> (HostedRelay, FakeRelayHTTPTransport) {
        let transport = FakeRelayHTTPTransport()
        let relay = HostedRelay(
            baseURL: Self.testBaseURL,
            bearerToken: Self.testBearerToken,
            transport: transport
        )
        try relay.register(publicKey: recipientKey)
        return (relay, transport)
    }

    // ── Core conformance ──────────────────────────────────────────────────────

    @Test("core conformance checklist (spec §6.2)")
    func coreConformance() throws {
        let recipient = LocalIdentity()
        let sender = LocalIdentity()
        let (relay, _) = try makeRelay(recipientKey: recipient.publicKey)
        try runCoreConformance(relay: relay, inboxKey: recipient.publicKey, senderIdentity: sender)
    }

    // ── HostedRelay-specific rows (spec §6.2 second table) ────────────────────

    @Test("register — POST /v1/register succeeds")
    func registerSucceeds() throws {
        let transport = FakeRelayHTTPTransport()
        let relay = HostedRelay(
            baseURL: Self.testBaseURL,
            bearerToken: Self.testBearerToken,
            transport: transport
        )
        let identity = LocalIdentity()
        // Must not throw.
        try relay.register(publicKey: identity.publicKey)
    }

    @Test("bearer token present on every request (spec §2.1 + §5.1)")
    func bearerTokenPresent() throws {
        // We verify via the fake: if the bearer token were missing the fake
        // server would need to check it, but for this test we verify the
        // transport receives it. Use a recording transport.
        let recordingTransport = RecordingRelayHTTPTransport()
        let relay = HostedRelay(
            baseURL: Self.testBaseURL,
            bearerToken: "expected-token",
            transport: recordingTransport
        )

        let recipient = LocalIdentity()
        let sender = LocalIdentity()
        let envelope = try makeTestEnvelope(sender: sender)

        // We can't call send without a real register; use recording to verify headers.
        // Inject a stubbed response for send.
        let sendURL = Self.testBaseURL.appendingPathComponent("v1/send/\(recipient.publicKey.hex)")
        recordingTransport.stub(url: sendURL, statusCode: 202,
                                body: #"{"accepted":true,"seqno":1}"#.data(using: .utf8)!)

        _ = try? relay.send(to: recipient.publicKey, message: envelope)

        // Verify bearer token and protocol version header were present.
        let sentRequests = recordingTransport.recordedRequests
        for req in sentRequests {
            #expect(req.headers["Authorization"] == "Bearer expected-token",
                    "Authorization header must be present on every request")
            #expect(req.headers["X-Sync-Protocol"] == "1",
                    "X-Sync-Protocol: 1 must be present on every request (spec §5.1)")
        }
    }

    @Test("401 response → authenticationFailed (spec §4)")
    func authFailureMaps401() throws {
        let transport = FakeRelayHTTPTransport()
        let relay = HostedRelay(
            baseURL: Self.testBaseURL,
            bearerToken: "bad-token",
            transport: transport
        )

        // Re-register doesn't auth-check (the fake always accepts register).
        // Manually verify: if send returned 401 we get authenticationFailed.
        // We use a stub transport to force 401.
        let stubTransport = StubbedRelayHTTPTransport(
            statusCode: 401,
            body: #"{"error":"token_invalid","detail":"invalid bearer token"}"#.data(using: .utf8)!
        )
        let relay401 = HostedRelay(
            baseURL: Self.testBaseURL,
            bearerToken: "bad",
            transport: stubTransport
        )
        let recipient = LocalIdentity()
        let sender = LocalIdentity()
        let envelope = try makeTestEnvelope(sender: sender)

        do {
            try relay401.send(to: recipient.publicKey, message: envelope)
            Issue.record("expected authenticationFailed, got no error")
        } catch SyncError.authenticationFailed {
            // correct
        } catch {
            Issue.record("expected authenticationFailed, got \(error)")
        }
    }

    @Test("404 response → peerUnreachable (spec §4)")
    func notFoundMapsPeerUnreachable() throws {
        let stubTransport = StubbedRelayHTTPTransport(
            statusCode: 404,
            body: #"{"error":"recipient_not_found","detail":"recipient public key not registered"}"#.data(using: .utf8)!
        )
        let relay = HostedRelay(
            baseURL: Self.testBaseURL,
            bearerToken: "tok",
            transport: stubTransport
        )
        let recipient = LocalIdentity()
        let sender = LocalIdentity()
        let envelope = try makeTestEnvelope(sender: sender)

        do {
            try relay.send(to: recipient.publicKey, message: envelope)
            Issue.record("expected peerUnreachable, got no error")
        } catch SyncError.peerUnreachable {
            // correct — 404 maps to peerUnreachable per spec §4
        } catch {
            Issue.record("expected peerUnreachable, got \(error)")
        }
    }

    @Test("409 response treated as success (spec §3.2 — server dedup)")
    func duplicateSend409TreatedAsSuccess() throws {
        let recipient = LocalIdentity()
        let sender = LocalIdentity()
        let (relay, _) = try makeRelay(recipientKey: recipient.publicKey)
        let envelope = try makeTestEnvelope(sender: sender, hlcSeed: 9_999)

        // First send: succeeds (202)
        try relay.send(to: recipient.publicKey, message: envelope)
        // Second send of SAME envelope: server returns 409 (dedup). Must NOT throw.
        try relay.send(to: recipient.publicKey, message: envelope)

        // After both sends (one real, one duped), inbox has exactly one item.
        // The HostedRelay cursor advanced on first drain, so a fresh drain sees 1.
        let received = relay.drain(for: recipient.publicKey)
        #expect(received.count == 1, "server-side dedup must prevent duplicate inbox entry")
    }

    @Test("cursor advances: poll with after={seqno} returns only newer envelopes (spec §1.2)")
    func cursorAdvances() throws {
        let recipient = LocalIdentity()
        let sender = LocalIdentity()
        let (relay, _) = try makeRelay(recipientKey: recipient.publicKey)

        // Send two distinct envelopes.
        let env1 = try makeTestEnvelope(sender: sender, hlcSeed: 1_000)
        let env2 = try makeTestEnvelope(sender: sender, hlcSeed: 2_000)

        try relay.send(to: recipient.publicKey, message: env1)

        // First drain: sees env1, cursor advances to seqno=1.
        let firstBatch = relay.drain(for: recipient.publicKey)
        #expect(firstBatch.count == 1)
        #expect(firstBatch[0].hlc.physicalTime == 1_000)

        try relay.send(to: recipient.publicKey, message: env2)

        // Second drain: sees only env2 (cursor skips past seqno=1).
        let secondBatch = relay.drain(for: recipient.publicKey)
        #expect(secondBatch.count == 1)
        #expect(secondBatch[0].hlc.physicalTime == 2_000)
    }

    @Test("network error on send → transportFailure thrown (spec §4)")
    func networkErrorMapsTranportFailure() throws {
        let brokenTransport = BrokenRelayHTTPTransport()
        let relay = HostedRelay(
            baseURL: Self.testBaseURL,
            bearerToken: "tok",
            transport: brokenTransport
        )
        let recipient = LocalIdentity()
        let sender = LocalIdentity()
        let envelope = try makeTestEnvelope(sender: sender)

        do {
            try relay.send(to: recipient.publicKey, message: envelope)
            Issue.record("expected transportFailure, got no error")
        } catch SyncError.transportFailure {
            // correct — network error maps to transportFailure per spec §4
        } catch {
            Issue.record("expected transportFailure, got \(error)")
        }
    }

    @Test("drain on network error returns [] (non-throwing, degraded gracefully)")
    func drainNetworkErrorReturnsEmpty() {
        let brokenTransport = BrokenRelayHTTPTransport()
        let relay = HostedRelay(
            baseURL: Self.testBaseURL,
            bearerToken: "tok",
            transport: brokenTransport
        )
        let recipient = LocalIdentity()
        // drain is non-throwing; network error must return [] not crash.
        let result = relay.drain(for: recipient.publicKey)
        #expect(result.isEmpty, "drain on network error must return [] (at-least-once retry on next cycle)")
    }
}
