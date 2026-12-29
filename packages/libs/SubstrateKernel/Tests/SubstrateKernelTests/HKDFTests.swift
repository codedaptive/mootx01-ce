// HKDFTests.swift
//
// Conformance tests for GrantHKDF (RFC 5869 HKDF-SHA256 over the in-repo
// SHA-256 primitive). Appendix A.1, A.2, and A.3 are the published RFC vectors
// and are checked byte for byte (PRK and OKM for each).
//
// Vector sources: RFC 5869 Appendix A.1, A.2, and A.3 (IETF, 2010;
// https://www.rfc-editor.org/rfc/rfc5869.txt);
// RFC 4231 TC-1, TC-2 and TC-6 for standalone HMAC-SHA256;
// and a grant-domain vector.

import Testing
@testable import SubstrateKernel

/// Conformance tests for the in-repo HKDF-SHA256 primitive.
@Suite("GrantHKDF RFC 5869 conformance")
struct HKDFTests {

    // MARK: - Helpers

    private func hex(_ bytes: [UInt8]) -> String {
        bytes.map { String(format: "%02x", $0) }.joined()
    }

    private func unhex(_ s: String) -> [UInt8] {
        var result: [UInt8] = []
        var index = s.startIndex
        while index < s.endIndex {
            let next = s.index(index, offsetBy: 2)
            result.append(UInt8(s[index..<next], radix: 16)!)
            index = next
        }
        return result
    }

    // MARK: - RFC 5869 Appendix A.1 (hash=SHA-256, basic usage)

    // IKM, salt, info, and L as given in RFC 5869 A.1.
    @Test
    func rfc5869_vector_A1_prk() {
        // RFC 5869 A.1: IKM = 0x0b * 22, salt = 0x000102...0c
        let ikm = [UInt8](repeating: 0x0b, count: 22)
        let salt = Array(0x00...0x0c) as [UInt8]
        let prk = GrantHKDF.extract(salt: salt, ikm: ikm)
        // Expected PRK from RFC 5869 A.1:
        let expected = unhex("077709362c2e32df0ddc3f0dc47bba6390b6c73bb50f9c3122ec844ad7c2b3e5")
        #expect(prk == expected, "A.1 PRK must match RFC 5869 Appendix A.1")
    }

    @Test
    func rfc5869_vector_A1_okm() {
        let ikm = [UInt8](repeating: 0x0b, count: 22)
        let salt = Array(0x00...0x0c) as [UInt8]
        let info = Array(0xf0...0xf9) as [UInt8]
        let prk = GrantHKDF.extract(salt: salt, ikm: ikm)
        let okm = GrantHKDF.expand(prk: prk, info: info, length: 42)
        // Expected OKM from RFC 5869 A.1:
        let expected = unhex("3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865")
        #expect(okm == expected, "A.1 OKM must match RFC 5869 Appendix A.1")
    }

    // MARK: - RFC 5869 Appendix A.2 (SHA-256, longer inputs and outputs)

    // Source: RFC 5869 Appendix A.2 "Test Case 2", https://www.rfc-editor.org/rfc/rfc5869.txt
    // IKM and salt are 80 octets each. Info is 80 octets (0xb0..0xff). L = 82.
    // The salt is binary and not a UTF-8 String, so these tests call extract and
    // expand directly rather than deriveKey, which takes a String salt.

    @Test
    func rfc5869_vector_A2_prk() {
        // IKM = 0x00..0x4f (80 octets), salt = 0x60..0xaf (80 octets), as in RFC 5869 A.2.
        let ikm = Array(0x00..<0x50) as [UInt8]
        let salt = Array(0x60..<0xb0) as [UInt8]
        let prk = GrantHKDF.extract(salt: salt, ikm: ikm)
        // Expected PRK from RFC 5869 A.2:
        let expected = unhex("06a6b88c5853361a06104c9ceb35b45cef760014904671014a193f40c15fc244")
        #expect(prk == expected, "RFC 5869 A.2 PRK must match Appendix A.2")
    }

    @Test
    func rfc5869_vector_A2_okm() {
        // IKM = 0x00..0x4f (80 octets), salt = 0x60..0xaf (80 octets), info = 0xb0..0xff (80 octets).
        let ikm = Array(0x00..<0x50) as [UInt8]
        let salt = Array(0x60..<0xb0) as [UInt8]
        let info = Array(0xb0...0xff) as [UInt8]
        let prk = GrantHKDF.extract(salt: salt, ikm: ikm)
        let okm = GrantHKDF.expand(prk: prk, info: info, length: 82)
        // Expected OKM from RFC 5869 A.2 (82 octets):
        let expected = unhex("b11e398dc80327a1c8e7f78c596a49344f012eda2d4efad8a050cc4c19afa97c59045a99cac7827271cb41c65e590e09da3275600c2f09b8367793a9aca3db71cc30c58179ec3e87c14c01d5c1f3434f1d87")
        #expect(okm == expected, "RFC 5869 A.2 OKM must match Appendix A.2")
    }

    // MARK: - Appendix A.3 (zero-length salt and info)

    @Test
    func rfc5869_vector_A3_okm() {
        // RFC 5869 A.3: IKM = 0x0b * 22, no salt, no info
        let ikm = [UInt8](repeating: 0x0b, count: 22)
        // No salt means salt = 0x00 * HashLen (32 bytes) per RFC 5869 §2.2.
        let salt = [UInt8](repeating: 0x00, count: 32)
        let prk = GrantHKDF.extract(salt: salt, ikm: ikm)
        let okm = GrantHKDF.expand(prk: prk, info: [], length: 42)
        // Expected OKM from RFC 5869 A.3:
        let expected = unhex("8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8")
        #expect(okm == expected, "A.3 OKM must match RFC 5869 Appendix A.3")
    }

    // MARK: - Expand branch parity

    // expand returns its accumulator directly when length is a whole number of
    // 32-byte blocks (64 here) and copies a prefix otherwise (82 here, which
    // accumulates 96 bytes). The two branches must produce the same bytes.
    // The salt is 80 ASCII "a" bytes so the Rust twin, whose public API takes
    // a UTF-8 salt, can use the same input.
    @Test
    func expandLength64MatchesPrefixOfLength82() {
        let ikm = Array(0x00..<0x50) as [UInt8]
        let salt = [UInt8](repeating: UInt8(ascii: "a"), count: 80)
        let info = Array(0xb0...0xff) as [UInt8]
        let prk = GrantHKDF.extract(salt: salt, ikm: ikm)
        let exact = GrantHKDF.expand(prk: prk, info: info, length: 64)
        let longer = GrantHKDF.expand(prk: prk, info: info, length: 82)
        #expect(exact.count == 64, "expand(length: 64) must return exactly 64 bytes")
        #expect(exact == Array(longer.prefix(64)), "expand(length: 64) must equal the first 64 bytes of expand(length: 82) for the same PRK and info")
    }

    // MARK: - Grant-domain conformance vector

    // Cross-port conformance vector: the same IKM, salt, and info must yield
    // byte-identical output on every port.
    @Test
    func grantDomainScopeKeyVector() {
        // Canonical 32-byte IKM (simulated Ed25519 raw private key).
        let ikm = [UInt8](repeating: 0xAB, count: 32)
        let salt = "mootx01.grant.scope-key.v1"
        // info = "scope|" + grantID (fixed UUID string for determinism)
        let info = Array("scope|12345678-1234-1234-1234-123456789ABC".utf8)
        let derived = GrantHKDF.deriveKey(
            inputKeyMaterial: ikm,
            salt: salt,
            info: info,
            outputByteCount: 32
        )
        #expect(derived.count == 32, "derived scope key must be 32 bytes")
        // The expected value is the single-round HKDF output (PRK→T(1)) for
        // these inputs, computed with Python's hmac module.
        let expected = unhex("fd23318310153a0ce2d588d1d226a612b45eec75e50d71515472eb333075d8e8")
        #expect(derived == expected, "grant-domain scope key must match cross-port conformance vector")
    }

    // MARK: - HMAC-SHA256 standalone

    // HMAC-SHA256 test vector from RFC 4231 §4.2 (Test Case 1).
    @Test
    func hmac_sha256_rfc4231_tc1() {
        let key = [UInt8](repeating: 0x0b, count: 20)
        let data = Array("Hi There".utf8)
        let mac = GrantHKDF.hmac(key: key, data: data)
        let expected = unhex("b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7")
        #expect(mac == expected, "HMAC-SHA256 TC1 must match RFC 4231 §4.2")
    }

    // RFC 4231 §4.3 (Test Case 2 — key = "Jefe", data = "what do ya want for nothing?")
    // Correct expected value confirmed against Python hmac.new("Jefe", msg, sha256).hexdigest().
    @Test
    func hmac_sha256_rfc4231_tc2() {
        let key = Array("Jefe".utf8)
        let data = Array("what do ya want for nothing?".utf8)
        let mac = GrantHKDF.hmac(key: key, data: data)
        let expected = unhex("5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843")
        #expect(mac == expected, "HMAC-SHA256 TC2 must match RFC 4231 §4.3")
    }

    // RFC 4231 §4.7 (Test Case 6): 131-byte key, longer than the 64-byte block,
    // so hmac takes the hashed-key branch.
    @Test
    func hmac_sha256_rfc4231_tc6() {
        let key = [UInt8](repeating: 0xaa, count: 131)
        let data = Array("Test Using Larger Than Block-Size Key - Hash Key First".utf8)
        let mac = GrantHKDF.hmac(key: key, data: data)
        let expected = unhex("60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54")
        #expect(mac == expected, "HMAC-SHA256 TC6 must match RFC 4231 §4.7")
    }
}

extension HKDFTests {
    @Test(arguments: [
        ([UInt8](repeating: 0x0b, count: 22), [UInt8](0x00...0x0c), [UInt8](0xf0...0xf9), 42,
         "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865"),
        ([UInt8](0x00..<0x50), [UInt8](0x60..<0xb0), [UInt8](0xb0...0xff), 82,
         "b11e398dc80327a1c8e7f78c596a49344f012eda2d4efad8a050cc4c19afa97c59045a99cac7827271cb41c65e590e09da3275600c2f09b8367793a9aca3db71cc30c58179ec3e87c14c01d5c1f3434f1d87"),
        ([UInt8](repeating: 0x0b, count: 22), [UInt8](), [UInt8](), 42,
         "8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8")
    ])
    func deriveKeyByteSaltRFC5869Vectors(
        _ vector: (ikm: [UInt8], salt: [UInt8], info: [UInt8], length: Int, expected: String)
    ) {
        let derived = GrantHKDF.deriveKey(
            inputKeyMaterial: vector.ikm, salt: vector.salt, info: vector.info, outputByteCount: vector.length
        )
        #expect(derived == unhex(vector.expected))
    }

    @Test(arguments: [
        ("mootx01.grant.scope-key.v1", [UInt8](repeating: 0xAB, count: 32),
         Array("scope|12345678-1234-1234-1234-123456789ABC".utf8), 32,
         Optional("fd23318310153a0ce2d588d1d226a612b45eec75e50d71515472eb333075d8e8")),
        (String(repeating: "a", count: 80), [UInt8](0x00..<0x50), [UInt8](0xb0...0xff), 82,
         Optional<String>.none)
    ])
    func deriveKeyStringSaltMatchesByteSaltOverUTF8(
        _ vector: (salt: String, ikm: [UInt8], info: [UInt8], length: Int, expected: String?)
    ) {
        let stringResult = GrantHKDF.deriveKey(
            inputKeyMaterial: vector.ikm, salt: vector.salt, info: vector.info, outputByteCount: vector.length
        )
        let byteSalt: [UInt8] = Array(vector.salt.utf8)
        let byteResult = GrantHKDF.deriveKey(
            inputKeyMaterial: vector.ikm, salt: byteSalt, info: vector.info, outputByteCount: vector.length
        )
        #expect(stringResult == byteResult)
        if let expected = vector.expected {
            #expect(stringResult == unhex(expected))
        }
    }
}
