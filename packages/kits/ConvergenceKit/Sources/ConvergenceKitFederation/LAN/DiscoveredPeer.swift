// DiscoveredPeer.swift — ConvergenceKitFederation
//
// The model of a peer estate found by LAN mDNS discovery.

// MARK: - Discovered Peer Model

/// A peer estate discovered via mDNS.
///
/// Carries the subset of identity information available from the TXT record
/// plus the resolved network endpoint.
///
/// TRUST NOTE: presence in this model does NOT imply trust. `isVerified` is
/// true only when the peer's fingerprint matches an entry already in the
/// known-fingerprints set (from `_fed_peers` via the engine layer). Even a
/// verified peer must complete the pairing handshake on the LANRelay before
/// any estate data flows. Discovery is reachability only, never authorization.
public struct DiscoveredPeer: Sendable, Hashable, Equatable {
    /// Short fingerprint from the peer's TXT record (16 hex chars).
    /// Identifies the estate; matches the fingerprint field in `_fed_peers`
    /// after a successful pairing ceremony.
    public let fingerprint: String

    /// Display name from the peer's TXT record.
    public let displayName: String

    /// Relay port the peer advertised in its TXT record.
    public let relayPort: UInt16

    /// Protocol version from the peer's TXT record.
    public let protocolVersion: String

    /// Textual description of the resolved endpoint (host + port or Bonjour name).
    /// Nil when the endpoint has not yet been resolved by NWBrowser.
    public let endpointDescription: String?

    /// True when this peer's fingerprint matches a known `_fed_peers` entry.
    ///
    /// TRUST NOTE: "verified" means "we have previously completed a signed
    /// pairing ceremony with this estate identity." It does NOT automatically
    /// open a session. The session lifecycle still requires user intent. A peer
    /// with `isVerified == false` is unknown to this estate; the user must
    /// initiate pairing before any federation session.
    public let isVerified: Bool

    public init(
        fingerprint: String,
        displayName: String,
        relayPort: UInt16,
        protocolVersion: String,
        endpointDescription: String?,
        isVerified: Bool
    ) {
        self.fingerprint = fingerprint
        self.displayName = displayName
        self.relayPort = relayPort
        self.protocolVersion = protocolVersion
        self.endpointDescription = endpointDescription
        self.isVerified = isVerified
    }
}
