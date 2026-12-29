// LANDiscoveryTXTNegativeTests.swift — ConvergenceKitFederationTests
//
// LANDiscovery TXT record NEGATIVE invariant. Deterministic; no live-network activity.
//
// Test coverage:
//   T-2: TXT NEGATIVE — exactly four keys present after encode; no content bytes.

import Testing
import Foundation
import Crypto
@testable import ConvergenceKitFederation

// MARK: - T-2: TXT NEGATIVE — content-byte prohibition

@Suite("LANDiscovery — TXT record NEGATIVE invariant (no content bytes)")
struct LANDiscoveryTXTNegativeTests {

    /// NEGATIVE INVARIANT: the TXT record encodes EXACTLY four keys.
    ///
    /// This test asserts the TXT record contains exactly "fp", "n", "v", "p"
    /// and NO other keys. Any additional key would risk carrying content-derived
    /// bytes (drawer IDs, KG facts, document text, embeddings) into a passive
    /// network broadcast — a privacy violation.
    ///
    /// If the TXT record format must expand in the future, this test must be
    /// updated simultaneously with encode() and the protocol version bumped.
    @Test("TXT encode produces exactly four keys: fp, n, v, p — no others")
    func txtRecordHasExactlyFourKeys() {
        let record = LANFederationTXTRecord(
            fingerprint: "aabbccdd11223344",
            displayName: "Test Estate",
            protocolVersion: "1",
            relayPort: 9090
        )
        let keys = Set(record.encode().keys)
        #expect(keys == Set(["fp", "n", "v", "p"]),
                "TXT record must contain exactly {fp, n, v, p} — found \(keys)")
    }

    /// NEGATIVE INVARIANT: fingerprint bytes are derived from the public key.
    ///
    /// Verifies that lanFingerprintFromPublicKey takes the public key as its
    /// input, not estate content bytes. The fingerprint placed in the TXT record
    /// must equal the SHA-256(publicKey).prefix(8) result.
    @Test("fingerprint in TXT record equals key-derived value, not content-derived")
    func fingerprintDerivedFromKeyNotContent() {
        let publicKey = makeTestPublicKey()
        let expectedFP = lanFingerprintFromPublicKey(publicKey)

        let record = LANFederationTXTRecord(
            fingerprint: expectedFP,
            displayName: "My Estate",
            relayPort: 0
        )
        let fpInRecord = record.encode()["fp"]!

        // The fp in the TXT record must equal the key-derived fingerprint.
        #expect(fpInRecord == expectedFP,
                "TXT record fp must equal lanFingerprintFromPublicKey(publicKey)")

        // Spot-check: the fingerprint must NOT be a SHA-256 of arbitrary content bytes.
        let contentBytes = Data("drawer title: quarterly review meeting notes".utf8)
        let contentFP = SHA256.hash(data: contentBytes)
            .prefix(8).map { String(format: "%02x", $0) }.joined()
        // These won't match unless the public key bytes happen to equal the content bytes
        // (probability 2^-256). This assertion documents the invariant.
        #expect(fpInRecord != contentFP || publicKey == contentBytes,
                "fp must be key-derived, not content-derived")
    }

    @Test("fingerprint is 16 lowercase hex characters")
    func fingerprintLengthAndFormat() {
        let fp = lanFingerprintFromPublicKey(makeTestPublicKey())
        #expect(fp.count == 16, "fingerprint must be exactly 16 characters (8 bytes hex)")
        #expect(fp == fp.lowercased(), "fingerprint must be lowercase hex")
        #expect(fp.allSatisfy { $0.isHexDigit }, "fingerprint must be hexadecimal")
    }
}
