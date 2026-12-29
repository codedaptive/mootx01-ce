// LANDiscovery.swift — ConvergenceKitFederation
// Over 150 lines: the module overview below is about 60 lines, and startDiscovery/stopDiscovery
// stay in the class body because they set the private stored flag `isActive`.
//
// LAN mDNS discovery for Federation.
//
// OVERVIEW
// --------
// Advertises and browses for Mootx01 estates on the local network using
// Bonjour/mDNS (service type "_mootx01-fed._tcp"). Two roles run in
// parallel when discovery is active:
//
//   Advertiser — NWListener publishes this estate's presence via a TXT
//                record carrying ONLY identity metadata (fingerprint,
//                display name, protocol version, relay port). No estate
//                content is ever included. See TXT Record Invariant below.
//
//   Browser    — NWBrowser finds other estates advertising the same service
//                type. Each discovered result is turned into a DiscoveredPeer.
//
// TRUST BOUNDARY
// --------------
// Discovery NEVER implies trust. Finding a peer's mDNS advertisement does
// not grant access to that peer's estate. The signed pairing handshake
// (QRPairingCoordinator) gates all trust decisions. The discovery layer
// only surfaces reachability and identity fingerprint.
//
// Peers are classified as `verified` when their fingerprint matches an entry
// already in the caller-supplied known-fingerprints set (i.e., a peer that
// has previously completed the signed pairing ceremony). This classification
// is informational only — it does NOT open a session or transmit any data.
//
// TXT RECORD INVARIANT (NEGATIVE — tested in LANDiscoveryTXTNegativeTests)
// -------------------------------------------
// The TXT record carries EXACTLY four keys: "fp", "n", "v", "p".
// No other keys are ever added. The values are:
//   fp — SHA256(ed25519_public_key).prefix(8) as lowercase hex (16 chars).
//        Identifies the estate without exposing the raw public key.
//   n  — User-chosen display name (truncated to 63 bytes UTF-8).
//   v  — Protocol version string ("1" for the discovery wire format).
//   p  — Relay port number as decimal string.
// Content-derived bytes (drawer IDs, KG facts, document content, embeddings,
// or any other estate data) MUST NOT appear in the TXT record. This invariant
// is enforced by construction: the encode function is the only TXT write path,
// and it accepts only the four typed parameters above.
//
// VISIBILITY (OFF BY DEFAULT)
// ---------------------------
// Three-position AirDrop-style toggle persisted in UserDefaults:
//   Off        — neither browse nor advertise; no mDNS traffic
//   WhileOpen  — active only while the app is foregrounded
//   Always     — active in background (meaningful on Mac resident)
//
// Both browsing and advertising gate on the current visibility. The default
// is Off — discovery does not begin until the user explicitly enables it.
//
// TESTABILITY SEAM
// ----------------
// All NWBrowser/NWListener I/O is abstracted behind the LANDiscoverySession
// protocol. Tests supply a class-based FakeLANDiscoverySession (in-memory,
// deterministic). Production uses NWLANDiscoverySession (Network.framework).
// This mirrors the RelayHTTPTransport / FakeRelayHTTPTransport precedent.
//
// The peer-found callback is passed directly into startBrowsing(_:), avoiding
// the awkward property-based wiring that value-type existentials make difficult.

import Foundation
import MootProductIdentity
import os

private let logger = Logger(
    subsystem: MootProductIdentity.Logging.subsystem,
    category: "ConvergenceKitFederation.LANDiscovery"
)

// MARK: - LANDiscovery

/// Manages LAN mDNS advertising and browsing for Federation.
///
/// Instantiate with this estate's Ed25519 public key (`LocalIdentity.publicKey`,
/// for fingerprint derivation), a display name, a relay port, and (optionally) a set of known peer fingerprints for
/// the `isVerified` classification.
///
/// Inject a `LANDiscoverySession` conformer at init for testability:
///   - Production: NWLANDiscoverySession (Network.framework)
///   - Tests: FakeLANDiscoverySession
///
/// Both `startDiscovery()` and `stopDiscovery()` are safe to call from any
/// thread. The internal lock guards the peers dictionary.
///
/// TRUST NOTE: `LANDiscovery` is a read-only surface. It discovers reachability
/// and identity fingerprints. It does NOT establish connections, transmit estate
/// data, or make trust decisions. Trust is the responsibility of the pairing
/// ceremony (QRPairingCoordinator) and the session lifecycle
/// (FederationSessionManager).
public final class LANDiscovery: @unchecked Sendable {
    // MARK: Configuration

    /// The TXT record this estate will advertise.
    public let localTXTRecord: LANFederationTXTRecord

    // MARK: State

    let lock = NSLock()
    private let session: any LANDiscoverySession
    var _peers: [String: DiscoveredPeer] = [:]  // keyed by fingerprint
    var knownFingerprints: Set<String>
    private var isActive: Bool = false

    // MARK: Init

    /// Create a LANDiscovery instance.
    ///
    /// - Parameters:
    ///   - publicKey: This estate's Ed25519 public key (from LocalIdentity.publicKey).
    ///                Used to derive the short fingerprint placed in the TXT record.
    ///   - displayName: User-chosen estate name. Truncated to 63 bytes UTF-8.
    ///   - relayPort: The LANRelay TCP port. Use 0 if not yet known.
    ///   - knownFingerprints: Fingerprints of previously-paired peers (from
    ///                        `_fed_peers` via the engine layer). Used to set
    ///                        `DiscoveredPeer.isVerified`. Callers should refresh
    ///                        this set after pairing events complete.
    ///   - session: The NW session conformer. Defaults to `NWLANDiscoverySession`.
    ///              Inject `FakeLANDiscoverySession` in tests.
    public init(
        publicKey: Data,
        displayName: String,
        relayPort: UInt16 = 0,
        knownFingerprints: Set<String> = [],
        session: any LANDiscoverySession = NWLANDiscoverySession()
    ) {
        let fp = lanFingerprintFromPublicKey(publicKey)
        self.localTXTRecord = LANFederationTXTRecord(
            fingerprint: fp,
            displayName: displayName,
            relayPort: relayPort
        )
        self.knownFingerprints = knownFingerprints
        self.session = session
    }

    // MARK: Public API

    /// All currently visible peers, keyed by fingerprint.
    ///
    /// Thread-safe read. Updated as NWBrowser results arrive.
    public var discoveredPeers: [String: DiscoveredPeer] {
        lock.withLock { _peers }
    }

    /// Convenience accessor returning an array of all current peers.
    public var discoveredPeersArray: [DiscoveredPeer] {
        lock.withLock { Array(_peers.values) }
    }

    /// Start advertising and browsing on the LAN.
    ///
    /// No-op if already active. Both advertising and browsing start together.
    /// Visibility semantics (Off/WhileOpen/Always) are enforced by the caller
    /// (e.g., the Federation panel) before calling this method — LANDiscovery
    /// itself does not read UserDefaults.
    ///
    /// - Throws: If the underlying NW session fails to start advertising.
    public func startDiscovery() throws {
        // Check and set isActive under one lock, so a second call is a no-op.
        var didActivate = false
        lock.withLock {
            if !isActive {
                isActive = true
                didActivate = true
            }
        }
        guard didActivate else { return }
        let txtRecord = localTXTRecord.encode()
        try session.startAdvertising(txtRecord: txtRecord, port: localTXTRecord.relayPort)
        session.startBrowsing { @Sendable [weak self] fingerprint, txtRecord, endpoint in
            self?.handlePeerFound(fingerprint: fingerprint, txtRecord: txtRecord, endpointDescription: endpoint)
        }
        logger.info("lan-discovery: started (fp=\(self.localTXTRecord.fingerprint, privacy: .public))")
    }

    /// Stop advertising and browsing. Clears the discovered peers list.
    ///
    /// Safe to call when not active.
    public func stopDiscovery() {
        var didDeactivate = false
        lock.withLock {
            if isActive {
                isActive = false
                _peers = [:]
                didDeactivate = true
            }
        }
        guard didDeactivate else { return }
        session.stopAdvertising()
        session.stopBrowsing()
        logger.info("lan-discovery: stopped")
    }
}
