// HostedRelay.swift — ConvergenceKitFederation
//
// HTTPS Relay conformer for the Federation SyncServer wire protocol.
//
// Implements the client side of the three v1 endpoints:
//   POST /v1/register        — register this estate's public key with the server
//   POST /v1/send/{hex}      — deliver a SignedEnvelope to a recipient's inbox
//   GET  /v1/inbox/{hex}     — poll the local estate's inbox (cursor-based)
//
// The spec is docs/reference/FEDERATION_SYNCSERVER_WIRE_PROTOCOL.md.
// The Relay protocol contract is CONVERGENCEKIT_INTERFACE.md §2 and §7.
//
// DESIGN: HostedRelay conforms to the synchronous Relay protocol. Network I/O
// is injected via RelayHTTPTransport (sync seam). Tests supply
// FakeRelayHTTPTransport (in-memory); production uses URLSessionRelayHTTPTransport
// (DispatchSemaphore bridge over URLSession.dataTask).
//
// CURSOR MANAGEMENT: drain(for:) advances a per-recipient cursor (the highest
// seqno seen). A fresh HostedRelay instance starts at cursor 0 for all
// recipients. The cursor is in-memory only — it is NOT persisted. On engine
// restart the cursor resets to 0, re-fetching all envelopes in the retention
// window (at-least-once delivery; LWW gate at the engine layer handles
// re-application idempotently).

import Foundation

// MARK: - HostedRelay

/// HTTPS `Relay` conformer that speaks the Federation SyncServer wire protocol.
///
/// Instantiate with a base URL and bearer token. The transport is injected for
/// testability; production callers use the default `URLSessionRelayHTTPTransport`.
///
/// ```swift
/// let relay = HostedRelay(baseURL: serverURL, bearerToken: myToken)
/// try relay.register(publicKey: identity.publicKey)
/// let engine = FederationSyncEngine(relay: relay)
/// ```
///
/// For tests, inject a `FakeRelayHTTPTransport` so no real network calls are made.
public final class HostedRelay: Relay, @unchecked Sendable {

    // MARK: Configuration

    /// Base URL for the relay server (e.g. `https://relay.example.com`).
    /// Endpoint paths are appended: `/v1/register`, `/v1/send/{hex}`, `/v1/inbox/{hex}`.
    public let baseURL: URL

    /// Bearer token included in every request's `Authorization` header.
    /// Authorizes transport admission; does not grant content trust (spec §2.1).
    public let bearerToken: String

    /// Injected HTTP transport. Use `URLSessionRelayHTTPTransport` (default) in
    /// production and `FakeRelayHTTPTransport` in tests.
    public let transport: any RelayHTTPTransport

    // MARK: Cursor state (in-memory, not persisted — at-least-once on restart)

    /// NSLock guarding mutable state (cursors). @unchecked Sendable because
    /// Data keys in a Dictionary are value types and access is lock-guarded.
    let lock = NSLock()
    /// In-memory inbox cursor per recipient public key. Stores the highest
    /// `seqno` seen from the server. Starts at 0 (fetch all retained envelopes).
    /// NOT persisted — resets on engine restart; the LWW gate handles re-delivery.
    var cursors: [Data: UInt64] = [:]

    // MARK: Init

    /// Create a hosted relay client.
    ///
    /// - Parameters:
    ///   - baseURL: Base URL of the SyncServer (no trailing slash).
    ///   - bearerToken: Bearer token for `Authorization` header (spec §2.1).
    ///   - transport: HTTP transport. Defaults to `URLSessionRelayHTTPTransport`.
    public init(
        baseURL: URL,
        bearerToken: String,
        transport: any RelayHTTPTransport = URLSessionRelayHTTPTransport()
    ) {
        self.baseURL = baseURL
        self.bearerToken = bearerToken
        self.transport = transport
    }

    // MARK: Standard headers (spec §1.2 and §5.1)

    /// Headers required on every request: bearer auth and protocol version.
    /// Content-Type is added separately for POST requests with a body.
    var baseHeaders: [String: String] {
        [
            "Authorization": "Bearer \(bearerToken)",
            // X-Sync-Protocol: 1 — protocol version header (spec §5.1).
            // The server rejects unrecognized versions with HTTP 400.
            "X-Sync-Protocol": "1",
        ]
    }
}
