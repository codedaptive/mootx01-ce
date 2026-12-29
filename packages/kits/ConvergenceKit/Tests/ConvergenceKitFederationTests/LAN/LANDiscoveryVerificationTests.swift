// LANDiscoveryVerificationTests.swift — ConvergenceKitFederationTests
//
// LANDiscovery peer verification classification. Deterministic; no live-network activity.
// FakeLANDiscoverySession is injected so NWBrowser/NWListener are never started.
//
// Test coverage:
//   T-7: Known fingerprint → isVerified = true classification.
//   T-8: Unknown fingerprint → isVerified = false classification.
//   T-9: updateKnownFingerprints reclassifies already-discovered peers.

import Testing
import Foundation
@testable import ConvergenceKitFederation

// MARK: - T-7 / T-8 / T-9: Peer verification

@Suite("LANDiscovery — peer verification classification")
struct LANDiscoveryVerificationTests {

    @Test("discovered peer with known fingerprint is classified isVerified = true")
    func knownFingerprintIsVerified() throws {
        let peerFP = lanFingerprintFromPublicKey(makeTestPublicKey())
        let fake = FakeLANDiscoverySession()
        let discovery = LANDiscovery(
            publicKey: makeTestPublicKey(),
            displayName: "Alice",
            knownFingerprints: [peerFP],
            session: fake
        )
        try discovery.startDiscovery()

        let peerTXT = LANFederationTXTRecord(fingerprint: peerFP, displayName: "Bob", relayPort: 9090)
        fake.simulatePeerFound(fingerprint: peerFP, txtRecord: peerTXT)

        #expect(discovery.discoveredPeers[peerFP]?.isVerified == true,
                "peer with known fingerprint must be classified as verified")
    }

    @Test("discovered peer with unknown fingerprint is classified isVerified = false")
    func unknownFingerprintIsNotVerified() throws {
        let peerFP = lanFingerprintFromPublicKey(makeTestPublicKey())
        let fake = FakeLANDiscoverySession()
        let discovery = LANDiscovery(
            publicKey: makeTestPublicKey(),
            displayName: "Alice",
            knownFingerprints: [],  // empty — no paired peers
            session: fake
        )
        try discovery.startDiscovery()

        let peerTXT = LANFederationTXTRecord(fingerprint: peerFP, displayName: "Carol", relayPort: 5050)
        fake.simulatePeerFound(fingerprint: peerFP, txtRecord: peerTXT)

        #expect(discovery.discoveredPeers[peerFP]?.isVerified == false,
                "peer with unknown fingerprint must be classified as unverified")
    }

    @Test("updateKnownFingerprints reclassifies already-discovered peers")
    func updateKnownFingerprintsReclassifies() throws {
        let peerFP = lanFingerprintFromPublicKey(makeTestPublicKey())
        let fake = FakeLANDiscoverySession()
        let discovery = LANDiscovery(
            publicKey: makeTestPublicKey(),
            displayName: "Alice",
            knownFingerprints: [],
            session: fake
        )
        try discovery.startDiscovery()

        // Inject peer while it is unknown.
        let peerTXT = LANFederationTXTRecord(fingerprint: peerFP, displayName: "Dave", relayPort: 7070)
        fake.simulatePeerFound(fingerprint: peerFP, txtRecord: peerTXT)
        #expect(discovery.discoveredPeers[peerFP]?.isVerified == false, "initially unverified")

        // Pairing ceremony completes; caller updates the known set.
        discovery.updateKnownFingerprints([peerFP])
        #expect(discovery.discoveredPeers[peerFP]?.isVerified == true,
                "peer must be reclassified as verified after updateKnownFingerprints")
    }

    @Test("updateKnownFingerprints with empty set un-verifies previously-verified peers")
    func updateKnownFingerprintsCanUnverify() throws {
        let peerFP = lanFingerprintFromPublicKey(makeTestPublicKey())
        let fake = FakeLANDiscoverySession()
        let discovery = LANDiscovery(
            publicKey: makeTestPublicKey(),
            displayName: "Alice",
            knownFingerprints: [peerFP],  // initially verified
            session: fake
        )
        try discovery.startDiscovery()

        let peerTXT = LANFederationTXTRecord(fingerprint: peerFP, displayName: "Eve", relayPort: 1234)
        fake.simulatePeerFound(fingerprint: peerFP, txtRecord: peerTXT)
        #expect(discovery.discoveredPeers[peerFP]?.isVerified == true, "initially verified")

        // Simulate a revocation / reload without the peer (e.g. after unpair).
        discovery.updateKnownFingerprints([])
        #expect(discovery.discoveredPeers[peerFP]?.isVerified == false,
                "peer must be un-verified after fingerprint removed from known set")
    }
}
