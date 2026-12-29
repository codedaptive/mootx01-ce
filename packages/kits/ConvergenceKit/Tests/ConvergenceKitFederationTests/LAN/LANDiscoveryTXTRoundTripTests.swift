// LANDiscoveryTXTRoundTripTests.swift — ConvergenceKitFederationTests
//
// LANDiscovery TXT record round-trip. Deterministic; no live-network activity.
//
// Test coverage:
//   T-1: TXT round-trip — encode then decode preserves all four fields.

import Testing
import Foundation
@testable import ConvergenceKitFederation

// MARK: - T-1: TXT round-trip

@Suite("LANDiscovery — TXT record round-trip")
struct LANDiscoveryTXTRoundTripTests {

    @Test("encode then decode preserves fingerprint, name, version, port")
    func txtRoundTrip() {
        let original = LANFederationTXTRecord(
            fingerprint: "aabbccdd11223344",
            displayName: "Alice's MacBook",
            protocolVersion: "1",
            relayPort: 4343
        )
        let encoded = original.encode()
        let decoded = LANFederationTXTRecord.decode(encoded)
        #expect(decoded != nil, "decode must succeed")
        #expect(decoded?.fingerprint == original.fingerprint)
        #expect(decoded?.displayName == original.displayName)
        #expect(decoded?.protocolVersion == original.protocolVersion)
        #expect(decoded?.relayPort == original.relayPort)
    }

    @Test("decode without mandatory fp field returns nil")
    func decodeWithoutFingerprintReturnsNil() {
        // Omit "fp" — the mandatory field. Decode must reject the record.
        let dict: [String: String] = [
            "n": "Alice",
            "v": "1",
            "p": "4343",
        ]
        #expect(LANFederationTXTRecord.decode(dict) == nil,
                "decode must return nil when fp is absent")
    }

    @Test("decode with partial fields uses defaults for n, v, p")
    func decodeWithPartialFieldsUsesDefaults() {
        let dict: [String: String] = ["fp": "aabbccdd11223344"]
        let result = LANFederationTXTRecord.decode(dict)
        #expect(result != nil)
        #expect(result?.displayName == "")
        #expect(result?.protocolVersion == "1")
        #expect(result?.relayPort == 0)
    }
}
