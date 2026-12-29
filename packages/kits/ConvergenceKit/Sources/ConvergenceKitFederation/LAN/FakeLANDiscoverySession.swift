// FakeLANDiscoverySession.swift — ConvergenceKitFederation
//
// The in-process LANDiscoverySession fake that tests drive.

// MARK: - FakeLANDiscoverySession (Tests)

/// In-process fake for LANDiscoverySession. Used in the LANDiscovery*Tests suites (Fingerprint, Lifecycle, Verification, VisibilityPolicy).
///
/// Records start/stop calls so tests can assert on the advertise/browse lifecycle.
/// `simulatePeerFound` injects synthetic peer events synchronously into the
/// discovery callback provided by LANDiscovery.startBrowsing.
///
/// This mirrors FakeRelayHTTPTransport's role for HostedRelay tests.
public final class FakeLANDiscoverySession: LANDiscoverySession, @unchecked Sendable {
    // MARK: Recorded call state (assertions in tests)

    /// Number of times startAdvertising was called.
    public private(set) var advertiseCallCount: Int = 0

    /// Number of times stopAdvertising was called.
    public private(set) var stopAdvertiseCallCount: Int = 0

    /// Number of times startBrowsing was called.
    public private(set) var browseCallCount: Int = 0

    /// Number of times stopBrowsing was called.
    public private(set) var stopBrowseCallCount: Int = 0

    /// The last TXT record dict passed to startAdvertising.
    public private(set) var lastAdvertisedTXTRecord: [String: String]? = nil

    /// Whether advertising is currently active.
    public private(set) var isAdvertising: Bool = false

    /// Whether browsing is currently active.
    public private(set) var isBrowsing: Bool = false

    /// The peer-found callback supplied by LANDiscovery.startBrowsing.
    /// Tests call simulatePeerFound to drive synthetic discovery events.
    private var peerFoundCallback: (@Sendable (String, LANFederationTXTRecord, String?) -> Void)?

    public init() {}

    public func startAdvertising(txtRecord: [String: String], port: UInt16) throws {
        advertiseCallCount += 1
        isAdvertising = true
        lastAdvertisedTXTRecord = txtRecord
    }

    public func stopAdvertising() {
        stopAdvertiseCallCount += 1
        isAdvertising = false
    }

    public func startBrowsing(onPeerFound: @escaping @Sendable (String, LANFederationTXTRecord, String?) -> Void) {
        browseCallCount += 1
        isBrowsing = true
        peerFoundCallback = onPeerFound
    }

    public func stopBrowsing() {
        stopBrowseCallCount += 1
        isBrowsing = false
        peerFoundCallback = nil
    }

    /// Inject a synthetic peer discovery event into the owning LANDiscovery.
    ///
    /// Call this from tests to simulate a peer appearing on the network.
    /// The callback is invoked synchronously on the calling thread.
    public func simulatePeerFound(
        fingerprint: String,
        txtRecord: LANFederationTXTRecord,
        endpoint: String? = "fake-peer.local"
    ) {
        peerFoundCallback?(fingerprint, txtRecord, endpoint)
    }
}
