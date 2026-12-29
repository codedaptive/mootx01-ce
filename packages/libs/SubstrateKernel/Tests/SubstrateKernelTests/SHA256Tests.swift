// SHA256Tests.swift
//
// Tests for `SHA256` (SHA256.swift): the FIPS 180-4 NIST published vectors,
// the RFC 6234 SHA-256 test cases (byte-API cases 1, 2, 3, 4, 6, 8, 10 and the
// randomtest Monte Carlo chain), the audit content-ID preimage vector, and the
// digest length invariant. These pin the audit content-ID primitive
// (cookbook §5.1) byte-for-byte. Hash calls wipe their tail, schedule and state
// buffers; these vectors check the returned digests for the tested inputs.
//
// RFC 6234 scope, as a fact about the API: the SHA-256 test cases 5, 7 and 9
// end in a partial final byte (FinalBits of 5, 3 and 3 bits: 0x68, 0x60 and
// 0xA0). The byte API `SHA256.hash(_ bytes: [UInt8])` takes whole bytes only,
// so those three cases cannot be expressed through it and are not in this file.
//
// The secureZero suite at the end tests the internal wipe helper in
// SHA256.swift.
//
// SHA-256 is pure integer math — no platform variability, no backend
// gating.

import Foundation  // String(format:) — Foundation overlay; required on non-Darwin
import Testing
@testable import SubstrateKernel

@Suite("SHA256")
struct SHA256Tests {

    /// Lowercase hex encoding of a digest.
    private func hex(_ bytes: [UInt8]) -> String {
        bytes.map { String(format: "%02x", $0) }.joined()
    }

    @Test("NIST vector: empty string")
    func nistEmptyString() {
        #expect(hex(SHA256.hash(Array("".utf8)))
            == "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
    }

    @Test("NIST vector: \"abc\"")
    func nistAbc() {
        #expect(hex(SHA256.hash(Array("abc".utf8)))
            == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
    }

    // Bridge to SubstrateTypes (SUBSTRATETYPES_SPEC §5.8, §5.9). SubstrateTypes computes no
    // SHA-256 (I-30 layering), so `ContentHash.tombstone` and `MerkleRoot.empty` are stored
    // there as byte literals. These tests pin SubstrateKernel's SHA-256 output for
    // the one-byte domain tags; SubstrateTypes pins its own literals.

    @Test("SHA-256 of the TOMBSTONE tag byte 0x02 is the digest pinned here")
    func tombstoneTagByteDigest() {
        #expect(hex(SHA256.hash([0x02]))
            == "dbc1b4c900ffe48d575b5da5c638040125f65db0fe3e24494b76ea986457d986")
    }

    @Test("SHA-256 of the INTERIOR tag byte 0x01 is the digest pinned here")
    func interiorTagByteDigest() {
        #expect(hex(SHA256.hash([0x01]))
            == "4bf5122f344554c53bde2ebb8cd2b7e3d1600ad631c385a5d7cce23c7785459a")
    }

    @Test("NIST vector: 56-byte two-block input (padding boundary)")
    func nistTwoBlock() {
        // 56-byte input — exercises the multi-block path + padding boundary.
        let m = "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
        #expect(hex(SHA256.hash(Array(m.utf8)))
            == "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1")
    }

    @Test("NIST vector: one million 'a' (block-looping exerciser)")
    func nistLongMillionA() {
        // One million 'a' — the classic FIPS exerciser for block looping.
        let m = [UInt8](repeating: UInt8(ascii: "a"), count: 1_000_000)
        #expect(hex(SHA256.hash(m))
            == "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0")
    }

    @Test("digest is always 32 bytes")
    func outputIs32Bytes() {
        #expect(SHA256.hash(Array("anything".utf8)).count == 32)
    }
}

// MARK: - Hex helpers for the RFC and content-ID vector suites

/// Decodes a hex literal into bytes. Whitespace is ignored, so a literal can be split
/// across lines with per-field comments. An odd length or a non-hex pair fails the test
/// through `#require` instead of trapping.
private func decodeHexLiteral(_ literal: String) throws -> [UInt8] {
    let digits = Array(literal.filter { !$0.isWhitespace })
    try #require(digits.count % 2 == 0, "hex literal must have an even digit count")
    var out: [UInt8] = []
    out.reserveCapacity(digits.count / 2)
    var i = 0
    while i < digits.count {
        let pair = String(digits[i ..< i + 2])
        out.append(try #require(UInt8(pair, radix: 16), "not a hex pair: \(pair)"))
        i += 2
    }
    return out
}

/// Lowercase hex encoding of a byte array.
private func encodeHexLowercase(_ bytes: [UInt8]) -> String {
    bytes.map { String(format: "%02x", $0) }.joined()
}

// MARK: - Audit content-ID preimage

@Suite("SHA256 audit content-ID vector")
struct SHA256AuditContentIDVectorTests {

    /// The 95-byte preimage that SubstrateLib `AuditGate.contentID` hashes, for the shared
    /// vector pinned by SubstrateLib AuditGateTests (testContentIDSharedVector). `AuditGate.contentID`
    /// hashes, in order: the estate uuid (16 bytes), the row uuid (16 bytes),
    /// hlc.wireBytes (16 bytes), the verb utf8 plus a 0x00 terminator, the three `after` bitmaps
    /// as u64 big-endian, the anchor udcCode as u64 big-endian, and the anchor qidPointer as
    /// u64 big-endian. The content ID is the first 16 bytes of SHA-256 over this preimage.
    /// Each field below is listed with its byte range; the ranges sum to 95.
    private static let preimageFields: [String] = [
        // [0..16)  estateUuid: UUID(uuid: (0,...,0,1)), 16 raw bytes in UUID order
        "00000000000000000000000000000001",
        // [16..32) rowId: UUID(uuid: (0,...,0,2))
        "00000000000000000000000000000002",
        // [32..48) hlc.wireBytes of HLC(physicalTime: 7, logicalCount: 0, nodeID: 0):
        //          physicalTime as u64 little-endian, logicalCount as u32 little-endian,
        //          nodeID as u32 little-endian
        "07000000000000000000000000000000",
        // [48..55) verb "mutate" as utf8, then the 0x00 terminator
        "6d757461746500",
        // [55..79) after = (0, 2, 0), each element as u64 big-endian
        "000000000000000000000000000000020000000000000000",
        // [79..87) afterAnchor.udcCode = 1, as u64 big-endian
        "0000000000000001",
        // [87..95) afterAnchor.qidPointer = 0, as u64 big-endian
        "0000000000000000",
    ]

    @Test("audit content-ID preimage is 95 bytes; its full SHA-256 is pinned here, the first 16 bytes are SubstrateLib's content ID")
    func auditContentIDPreimageDigest() throws {
        let preimage = try decodeHexLiteral(Self.preimageFields.joined())
        try #require(preimage.count == 95, "content-ID preimage must be 95 bytes")
        #expect(encodeHexLowercase(SHA256.hash(preimage))
            == "eba1f4509f84abe2a472d99fb621334bdd7240b1b3468c5ccd53d8b3b6018a2c")
    }

    @Test("first 16 digest bytes are the pinned content-ID UUID fold")
    func contentIDFoldMatchesPinnedUUID() throws {
        let preimage = try decodeHexLiteral(Self.preimageFields.joined())
        let digest = SHA256.hash(preimage)
        #expect(encodeHexLowercase(Array(digest.prefix(16))) == "eba1f4509f84abe2a472d99fb621334b")
    }
}

// MARK: - RFC 6234 SHA-256 test cases through the byte API

@Suite("SHA256 RFC 6234 test cases")
struct SHA256RFC6234Tests {

    @Test("RFC 6234 TEST1: \"abc\"")
    func test1Abc() {
        #expect(encodeHexLowercase(SHA256.hash(Array("abc".utf8))).uppercased()
            == "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD")
    }

    @Test("RFC 6234 TEST2_1: 56-byte two-block message")
    func test2TwoBlock() {
        let m = "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
        #expect(encodeHexLowercase(SHA256.hash(Array(m.utf8))).uppercased()
            == "248D6A61D20638B8E5C026930C3E6039A33CE45964FF2167F6ECEDD419DB06C1")
    }

    @Test("RFC 6234 TEST3: one million 'a'")
    func test3MillionA() {
        let m = [UInt8](repeating: UInt8(ascii: "a"), count: 1_000_000)
        #expect(encodeHexLowercase(SHA256.hash(m)).uppercased()
            == "CDC76E5C9914FB9281A1C7E284D73E67F1809A48A497200E046D39CCC7112CD0")
    }

    @Test("RFC 6234 TEST4: 64-byte block repeated 10 times (640 bytes)")
    func test4Repeated() {
        // TEST4 is the 32-byte unit "0123456701234567..." twice, which is 64 bytes;
        // the RFC repeats that 64-byte block 10 times.
        let unit = Array("01234567012345670123456701234567".utf8)
        var input: [UInt8] = []
        for _ in 0..<10 {
            input += unit
            input += unit
        }
        #expect(input.count == 640)
        #expect(encodeHexLowercase(SHA256.hash(input)).uppercased()
            == "594847328451BDFA85056225462CC1D867D877FB388DF0CE35F25AB5562BFBB5")
    }

    @Test("RFC 6234 TEST6: single byte 0x19")
    func test6SingleByte() {
        #expect(encodeHexLowercase(SHA256.hash([0x19])).uppercased()
            == "68AA2E2EE5DFF96E3355E6C7EE373E3D6A4E17F75F9518D843709C0C9BC3E3D4")
    }

    @Test("RFC 6234 TEST8_256: 16-byte input")
    func test8Sixteen() throws {
        let input = try decodeHexLiteral("e3d72570dcdd787ce3887ab2cd684652")
        try #require(input.count == 16)
        #expect(encodeHexLowercase(SHA256.hash(input)).uppercased()
            == "175EE69B02BA9B58E2B0A5FD13819CEA573F3940A94F825128CF4209BEABB4E8")
    }

    @Test("RFC 6234 TEST10_256: 163-byte input")
    func test10OneSixtyThreeBytes() throws {
        let input = try decodeHexLiteral("""
            8326754e2277372f4fc12b20527afef04d8a056971b11ad57123a7c137760000d7bef6f3c1f7a9083aa39d810db310777dab8b1e7f02b84a26c773325f8b2374de7a4b5a58cb5c5cf35bcee6fb946e5bd694fa593a8beb3f9d6592ecedaa66ca82a29d0c51bcf9336230e5d784e4c0a43f8d79a30a165cbabe452b774b9c7109a97d138f129228966f6c0adc106aad5a9fdd30825769b2c671af6759df28eb393d54d6
            """)
        try #require(input.count == 163)
        #expect(encodeHexLowercase(SHA256.hash(input)).uppercased()
            == "97DBCA7DF46D62C8A422C941DD7E835B8AD3361763F7E9B2D95F4F0DA6E1CCBC")
    }

    @Test("RFC 6234 randomtest: SHA256_SEED, four rounds of the 1002-step chain")
    func randomtestFourRounds() throws {
        // shatest.c randomtest: MD[0..2] = seed; MD[i] = SHA256(MD[i-3] || MD[i-2] || MD[i-1])
        // for i = 3..1002; the next round's seed is MD[1002]. Four rounds, each checked
        // against the RFC's listed results.
        var seed = try decodeHexLiteral("f41ece2613e4573915696b5adcd51ca328be3bf566a9ca99c9ceb0279c1cb0a7")
        let expected = [
            "83D28614D49C3ADC1D6FC05DB5F48037C056F8D2A4CE44EC6457DEA5DD797CD1",
            "99DBE3127EF2E93DD9322D6A07909EB33B63995E529B3F954B8581621BB74D39",
            "8D4BE295BB64661CA3C7EFD129A2F725B33072DBDDE32385B9A87B9AF88EA76F",
            "40AF5D3F9716B040DF9408E31536B70FF906EC51B00447CA97D7DD97C12411F4",
        ]
        for round in 0..<4 {
            var md: [[UInt8]] = [seed, seed, seed]
            for i in 3...1002 {
                md.append(SHA256.hash(md[i - 3] + md[i - 2] + md[i - 1]))
            }
            seed = md[1002]
            #expect(encodeHexLowercase(seed).uppercased() == expected[round], "randomtest round \(round)")
        }
    }
}

// MARK: - secureZero
@Suite("secureZero wipe helper")
struct SecureZeroTests {

    @Test("secureZero zeroes a [UInt8] and keeps its count")
    func wipesByteBuffer() {
        var buffer = [UInt8](repeating: 0xAA, count: 64)
        secureZero(&buffer)
        #expect(buffer.count == 64, "secureZero must not change the element count")
        #expect(buffer.allSatisfy { $0 == 0 }, "every byte must be zero after secureZero")
    }

    @Test("secureZero zeroes a [UInt32] and keeps its count")
    func wipesWordBuffer() {
        var buffer = [UInt32](repeating: 0xDEAD_BEEF, count: 16)
        secureZero(&buffer)
        #expect(buffer.count == 16, "secureZero must not change the element count")
        #expect(buffer.allSatisfy { $0 == 0 }, "every word must be zero after secureZero")
    }

    @Test("secureZero on an empty buffer leaves it empty")
    func emptyBufferIsNoOp() {
        // Boundary: the wipe must not depend on a non-nil base address, since an
        // empty array has none.
        var buffer: [UInt8] = []
        secureZero(&buffer)
        #expect(buffer.isEmpty)
    }
}
