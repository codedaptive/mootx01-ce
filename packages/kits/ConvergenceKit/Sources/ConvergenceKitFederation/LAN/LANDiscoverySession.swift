// LANDiscoverySession.swift — ConvergenceKitFederation
//
// The protocol seam over NWBrowser + NWListener that LANDiscovery drives.

// MARK: - Protocol Seam

/// Abstraction over NWBrowser + NWListener for testability.
///
/// Production conformer: NWLANDiscoverySession (Network.framework, class).
/// Test conformer: FakeLANDiscoverySession (in-process, class).
///
/// This mirrors the RelayHTTPTransport / FakeRelayHTTPTransport precedent
/// (HostedRelay injects the transport; LANDiscovery injects the session).
/// Tests never spin up real NW stacks — they inject fake sessions and
/// drive discovery events synchronously.
///
/// Both conformers are AnyObject (class-only). This allows LANDiscovery to
/// hold a strong reference to the session and read back state after calls,
/// which is not possible with value-type (struct) existentials.
public protocol LANDiscoverySession: AnyObject, Sendable {
    /// Start advertising this estate on the LAN.
    ///
    /// - Parameters:
    ///   - txtRecord: The encoded TXT record ([String: String] from LANFederationTXTRecord.encode()).
    ///   - port: The TCP port to advertise (0 = OS-assigned).
    func startAdvertising(txtRecord: [String: String], port: UInt16) throws

    /// Stop advertising. Safe to call when not advertising.
    func stopAdvertising()

    /// Start browsing for peers advertising `_mootx01-fed._tcp`.
    ///
    /// - Parameter onPeerFound: Called for each discovered peer. The callback
    ///   receives: fingerprint string, decoded TXT record, optional endpoint
    ///   description. Called from the session's internal queue — callers must
    ///   synchronize if they update UI state. The closure must be @Sendable
    ///   because it is captured and invoked from background NW dispatch queues.
    func startBrowsing(onPeerFound: @escaping @Sendable (String, LANFederationTXTRecord, String?) -> Void)

    /// Stop browsing. Safe to call when not browsing.
    func stopBrowsing()
}
