// LANDiscoveryLifecycleTests.swift — ConvergenceKitFederationTests
//
// LANDiscovery start/stop lifecycle. Deterministic; no live-network activity.
// FakeLANDiscoverySession is injected so NWBrowser/NWListener are never started.
//
// Test coverage:
//   T-4: startDiscovery starts both advertising and browsing on the session.
//   T-5: stopDiscovery stops both and clears peers.
//   T-6: startDiscovery is idempotent — second call is a no-op.
//   Also: the TXT record startDiscovery advertises has exactly the four keys.

import Testing
import Foundation
@testable import ConvergenceKitFederation

// MARK: - T-4 / T-5 / T-6: Lifecycle

@Suite("LANDiscovery — lifecycle")
struct LANDiscoveryLifecycleTests {

    @Test("startDiscovery calls startAdvertising and startBrowsing exactly once each")
    func startDiscoveryStartsBoth() throws {
        let fake = FakeLANDiscoverySession()
        let discovery = LANDiscovery(publicKey: makeTestPublicKey(), displayName: "Alice", session: fake)
        try discovery.startDiscovery()
        #expect(fake.advertiseCallCount == 1, "startAdvertising must be called once")
        #expect(fake.browseCallCount == 1, "startBrowsing must be called once")
        #expect(fake.isAdvertising)
        #expect(fake.isBrowsing)
    }

    @Test("stopDiscovery calls stopAdvertising and stopBrowsing and clears peers")
    func stopDiscoveryClearsPeers() throws {
        let fake = FakeLANDiscoverySession()
        let discovery = LANDiscovery(publicKey: makeTestPublicKey(), displayName: "Alice", session: fake)
        try discovery.startDiscovery()

        // Inject a synthetic peer via the fake session.
        let peerFP = lanFingerprintFromPublicKey(makeTestPublicKey())
        let peerTXT = LANFederationTXTRecord(fingerprint: peerFP, displayName: "Bob", relayPort: 4343)
        fake.simulatePeerFound(fingerprint: peerFP, txtRecord: peerTXT)
        #expect(discovery.discoveredPeers[peerFP] != nil, "peer must be visible after inject")

        discovery.stopDiscovery()
        #expect(discovery.discoveredPeersArray.isEmpty, "peers must be cleared after stopDiscovery")
        #expect(fake.stopAdvertiseCallCount == 1)
        #expect(fake.stopBrowseCallCount == 1)
        #expect(!fake.isAdvertising)
        #expect(!fake.isBrowsing)
    }

    @Test("startDiscovery is idempotent — second call is a no-op")
    func startDiscoveryIdempotent() throws {
        let fake = FakeLANDiscoverySession()
        let discovery = LANDiscovery(publicKey: makeTestPublicKey(), displayName: "Alice", session: fake)
        try discovery.startDiscovery()
        try discovery.startDiscovery()  // second call — must be ignored
        #expect(fake.advertiseCallCount == 1, "startAdvertising must only be called once")
        #expect(fake.browseCallCount == 1, "startBrowsing must only be called once")
    }

    @Test("startDiscovery advertises the correct TXT record keys")
    func startDiscoveryAdvertisesCorrectTXTRecord() throws {
        let key = makeTestPublicKey()
        let fake = FakeLANDiscoverySession()
        let discovery = LANDiscovery(publicKey: key, displayName: "MyEstate", relayPort: 7070, session: fake)
        try discovery.startDiscovery()

        let txt = fake.lastAdvertisedTXTRecord
        #expect(txt != nil)
        // Verify only the four expected keys are present.
        #expect(Set(txt!.keys) == Set(["fp", "n", "v", "p"]),
                "advertised TXT must have exactly four keys")
        // Verify fingerprint matches key derivation.
        #expect(txt!["fp"]! == lanFingerprintFromPublicKey(key))
        // Verify name is present.
        #expect(txt!["n"]! == "MyEstate")
    }
}
