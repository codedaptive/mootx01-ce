// LANDiscoveryFingerprintTests.swift — ConvergenceKitFederationTests
//
// LANDiscovery fingerprint derivation. Deterministic; no live-network activity.
// FakeLANDiscoverySession is injected so NWBrowser/NWListener are never started.
//
// Test coverage:
//   T-10: Fingerprint derivation — different keys produce different fingerprints.
//   T-11: Fingerprint is deterministic for the same key.
//   T-12: LANDiscovery.localTXTRecord.fingerprint matches lanFingerprintFromPublicKey.

import Testing
import Foundation
@testable import ConvergenceKitFederation

// MARK: - T-10 / T-11 / T-12: Fingerprint derivation

@Suite("LANDiscovery — fingerprint derivation")
struct LANDiscoveryFingerprintTests {

    @Test("different public keys produce different fingerprints")
    func distinctKeysDifferentFingerprints() {
        // Collision probability: 1 / 2^64. If this flakes, something is deeply wrong.
        let fp1 = lanFingerprintFromPublicKey(makeTestPublicKey())
        let fp2 = lanFingerprintFromPublicKey(makeTestPublicKey())
        #expect(fp1 != fp2)
    }

    @Test("same public key always produces the same fingerprint")
    func sameKeyDeterministicFingerprint() {
        let key = makeTestPublicKey()
        #expect(lanFingerprintFromPublicKey(key) == lanFingerprintFromPublicKey(key))
    }

    @Test("LANDiscovery.localTXTRecord.fingerprint uses the supplied public key")
    func localTXTRecordUsesKeyFingerprint() {
        let key = makeTestPublicKey()
        let discovery = LANDiscovery(
            publicKey: key,
            displayName: "Test",
            session: FakeLANDiscoverySession()
        )
        #expect(discovery.localTXTRecord.fingerprint == lanFingerprintFromPublicKey(key))
    }
}
