// LANDiscovery+PeerEvents.swift — ConvergenceKitFederation
//
// LANDiscovery's handling of peer found and peer lost events from the session.

import Foundation
import MootProductIdentity
import os

private let logger = Logger(
    subsystem: MootProductIdentity.Logging.subsystem,
    category: "ConvergenceKitFederation.LANDiscovery"
)

extension LANDiscovery {
    // MARK: Internal peer update

    /// Handle a peer discovered by the session. Called from the session's
    /// startBrowsing callback.
    ///
    /// - Parameters:
    ///   - fingerprint: The peer's "fp" TXT value.
    ///   - txtRecord: The full decoded TXT record.
    ///   - endpointDescription: Human-readable endpoint string, or nil.
    func handlePeerFound(
        fingerprint: String,
        txtRecord: LANFederationTXTRecord,
        endpointDescription: String?
    ) {
        let isVerified: Bool
        lock.lock()
        isVerified = knownFingerprints.contains(fingerprint)
        lock.unlock()

        let peer = DiscoveredPeer(
            fingerprint: fingerprint,
            displayName: txtRecord.displayName,
            relayPort: txtRecord.relayPort,
            protocolVersion: txtRecord.protocolVersion,
            endpointDescription: endpointDescription,
            isVerified: isVerified
        )
        lock.withLock { _peers[fingerprint] = peer }
        logger.debug("lan-discovery: found peer fp=\(fingerprint, privacy: .public) name=\(txtRecord.displayName, privacy: .private) verified=\(isVerified, privacy: .public)")
    }

    /// Remove a peer that is no longer advertising.
    func handlePeerLost(fingerprint: String) {
        lock.lock()
        _peers.removeValue(forKey: fingerprint)
        lock.unlock()
        logger.debug("lan-discovery: lost peer fp=\(fingerprint, privacy: .public)")
    }
}
