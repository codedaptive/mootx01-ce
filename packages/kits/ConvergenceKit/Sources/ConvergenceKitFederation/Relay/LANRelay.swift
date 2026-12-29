// LANRelay.swift — ConvergenceKitFederation
//
// LANRelay: the third Relay conformer. Delivers SignedEnvelopes over an
// identity-pinned TLS channel on the local network.
//
// CONTRACT (INTERFACE §2, `Relay` protocol):
//   send(to:message:)  — writes the envelope to the peer via the injected transport.
//   drain(for:)        — reads and clears the transport's receive buffer for the recipient.
//
// DESIGN — LANRelay holds no inbox. It delegates both Relay operations to an
//   injected LANRelayTransport, which owns all socket I/O:
//     send(to:message:)  → transport.send(to:message:)   throws on failure
//     drain(for:)        → transport.drain(for:)         non-throwing
//
//   A production transport wraps NWConnection (send) and NWListener (receive),
//   with TLS configured via LANRelayTLSConfig. The kit ships no production
//   conformer; the caller supplies one.
//
//   Tests inject FakeLANRelayTransport, which routes send() straight to its own
//   in-memory inboxes dict. No sockets are involved, and tests call relay.drain().
//
// TLS IDENTITY PINNING:
//   Production transport uses a self-signed P-256 certificate whose Subject
//   Alternative Name extension carries the hex fingerprint of the estate's Ed25519
//   public key (the identity persisted in _fed_identity). A custom
//   sec_protocol_options_set_verify_block (see LANRelayTLSConfig+NWParameters.swift) accepts ONLY
//   connections whose certificate fingerprint appears in _fed_peers.
//
//   Unknown peer → TLS handshake refused → send() throws SyncError.peerUnreachable.
//   This is the MITM defense for recurring connections (SAS is the first-contact
//   guarantee; the pinned cert is the recurring-connection guarantee).
//
// DESIGN CONSTRAINTS:
//   - drain(for:) is NON-THROWING per the Relay protocol. Network errors must not
//     propagate from drain; the at-least-once guarantee comes from the durable outbox
//     retrying on the next push() cycle.
//   - LANRelay.send(to:message:) DOES throw (SyncError) on transport failure,
//     consistent with HostedRelay and the Relay protocol contract.
//   - drain(for:) clears the recipient's inbound envelopes, as the Relay contract requires.
//   - No cursor management (unlike HostedRelay). The buffer is ephemeral: a restart
//     clears it, and the durable outbox handles re-delivery.
//
// PLATFORM SCOPE:
//   LANRelay is Apple-only.
//
// Spec references:
//   - docs/reference/CONVERGENCEKIT_INTERFACE.md §2 (`Relay` protocol)
// Pairing and synchronization remain on-demand and explicitly authorized.

// MARK: - LANRelay

/// LAN Relay conformer — the third Relay implementation.
///
/// Delivers `SignedEnvelope` values over an identity-pinned TLS channel on the
/// local network. Designed as "FederationRelay's buffer semantics extended over
/// a TLS socket": the contract is identical; the transport is real TCP/TLS rather
/// than in-process dictionary writes.
///
/// Usage (production — inject a real NW transport):
/// ```swift
/// let tlsConfig = LANRelayTLSConfig(localIdentity: identity, knownPeers: fedPeersSet)
/// let transport = MyLANRelayTransport(tlsConfig: tlsConfig)  // caller-supplied conformer
/// let relay = LANRelay(transport: transport)
/// let engine = FederationSyncEngine(relay: relay)
/// try await engine.enable(manifest: manifest, storage: storage)
/// ```
///
/// Usage (tests — inject the fake):
/// ```swift
/// let transport = FakeLANRelayTransport()
/// let relay = LANRelay(transport: transport)
/// // conformance fixture runs unchanged
/// ```
///
/// Relay contract:
///   - `send(to:message:)` — forwards to the injected transport. Throws on
///     transport failure or TLS rejection (unknown key).
///   - `drain(for:)` — returns the transport's inbound envelopes for the recipient. Non-throwing.
///   - `closeChannel()` — closes the transport channel; subsequent `send()` calls
///     throw so the engine retains outbox entries. Called by `DaemonFederationService`
///     as the session-end invariant: channel close FIRST, then engine.disable().
public final class LANRelay: Relay, @unchecked Sendable {

    // MARK: Injected transport

    /// The transport seam (production: NWTransport; tests: FakeLANRelayTransport).
    let transport: any LANRelayTransport

    // MARK: Init

    /// Create a LANRelay with an injected transport.
    ///
    /// - Parameter transport: The transport implementation to use. The kit
    ///   ships no production conformer of `LANRelayTransport`; the caller
    ///   supplies one. Tests supply `FakeLANRelayTransport`.
    public init(transport: any LANRelayTransport) {
        self.transport = transport
    }
}
