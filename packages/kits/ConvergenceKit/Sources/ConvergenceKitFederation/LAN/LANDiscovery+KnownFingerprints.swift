// LANDiscovery+KnownFingerprints.swift — ConvergenceKitFederation
//
// LANDiscovery's update of the known-paired fingerprint set.

import Foundation

extension LANDiscovery {
    /// Update the set of known-paired fingerprints.
    ///
    /// Call after a pairing ceremony completes or after loading
    /// `_fed_peers` from storage on engine enable. Re-classifies all currently
    /// visible peers.
    public func updateKnownFingerprints(_ fingerprints: Set<String>) {
        lock.withLock {
            knownFingerprints = fingerprints
            _peers = _peers.mapValues { peer in
                let nowVerified = fingerprints.contains(peer.fingerprint)
                guard peer.isVerified != nowVerified else { return peer }
                return DiscoveredPeer(
                    fingerprint: peer.fingerprint,
                    displayName: peer.displayName,
                    relayPort: peer.relayPort,
                    protocolVersion: peer.protocolVersion,
                    endpointDescription: peer.endpointDescription,
                    isVerified: nowVerified
                )
            }
        }
    }
}
