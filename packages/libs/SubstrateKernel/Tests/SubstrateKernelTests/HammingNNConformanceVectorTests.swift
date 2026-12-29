// HammingNNConformanceVectorTests.swift
//
// Conformance vectors for HammingNN.topK, shared with the Rust port. The fixture
// Tests/Fixtures/hamming_nn_vectors.txt holds the 32 cases of the harness vector
// docs/validation/substrate_math_performance/test-harness/vectors/hamming_nn.json
// (primitive hamming_nn), one record per case. Its header records the source path
// and the SHA-256 of that JSON.
//
// Decoding of the fixture, as the harness HammingNN primitive reads the JSON:
//   - The anchor and each cohort fingerprint are 32 raw bytes. Block k is bytes
//     [8k, 8k+8) read as a little-endian UInt64, block 0 first (the
//     Fingerprint256.wireBytes order).
//   - A row id is the 16 raw bytes of the JSON id, in order, as UUID(uuid:).
//   - blocks_bitmask is one byte, passed as BlockMask(rawValue:). Bit k selects block k.
//   - k and distance are 4-byte little-endian hex in the JSON and are decimal in the fixture.
//
// Serialization for the CRC: per case in order, per hit in order, the 16 id bytes
// followed by the distance as u32 little-endian, with no delimiters. The CRC is
// CRC-32/ISO-HDLC (the zlib.crc32 polynomial). The harness writes output_crc32 as
// the u32 in little-endian bytes, hex encoded, so the harness text 0xeac615f1 is
// the numeric CRC 0xf115c6ea.
//
// A missing or malformed fixture fails the test. Nothing here skips.

import Foundation
import Testing
@testable import SubstrateKernel
import SubstrateTypes

/// One fixture record: a case line, its cohort (c lines), its expected hits (h lines).
private struct HammingNNFixtureCase {
    let id: String
    let anchor: [UInt8]
    let blocksMask: UInt8
    let k: Int
    var cohort: [(id: [UInt8], fingerprint: [UInt8])] = []
    var hits: [(id: [UInt8], distance: Int)] = []
}

private enum HammingNNFixtureError: Error, CustomStringConvertible {
    case malformed(line: Int, text: String)
    case unterminated(caseID: String)

    var description: String {
        switch self {
        case let .malformed(line, text):
            return "fixture line \(line) is malformed: \(text)"
        case let .unterminated(caseID):
            return "fixture case \(caseID) has no end line"
        }
    }
}

/// Lowercase hex encoding of a byte array.
private func hexLowercase(_ bytes: [UInt8]) -> String {
    bytes.map { String(format: "%02x", $0) }.joined()
}

/// Value of one lowercase or uppercase hex digit, or nil when the byte is not a hex digit.
private func hexNibble(_ c: UInt8) -> UInt8? {
    switch c {
    case UInt8(ascii: "0")...UInt8(ascii: "9"): return c - UInt8(ascii: "0")
    case UInt8(ascii: "a")...UInt8(ascii: "f"): return c - UInt8(ascii: "a") + 10
    case UInt8(ascii: "A")...UInt8(ascii: "F"): return c - UInt8(ascii: "A") + 10
    default: return nil
    }
}

/// Decodes hex text into exactly `count` bytes, or returns nil when the text is not that many bytes of hex.
private func hexToBytes(_ text: String, count: Int) -> [UInt8]? {
    let digits = Array(text.utf8)
    guard digits.count == 2 * count else { return nil }
    var out: [UInt8] = []
    out.reserveCapacity(count)
    var i = 0
    while i < digits.count {
        guard let hi = hexNibble(digits[i]), let lo = hexNibble(digits[i + 1]) else { return nil }
        out.append((hi << 4) | lo)
        i += 2
    }
    return out
}

/// Builds a Fingerprint256 from its 32 raw wire bytes. Block k is bytes [8k, 8k+8) read as a
/// little-endian UInt64, which matches Fingerprint256.wireBytes (block 0 first).
private func fingerprintFromWire(_ b: [UInt8]) -> Fingerprint256 {
    func block(_ k: Int) -> UInt64 {
        var v: UInt64 = 0
        for j in 0..<8 {
            v |= UInt64(b[8 * k + j]) << (8 * UInt64(j))
        }
        return v
    }
    return Fingerprint256(block0: block(0), block1: block(1), block2: block(2), block3: block(3))
}

/// Builds a UUID from 16 raw bytes, taken in order. This is the order the harness uses for row ids.
private func uuidFromBytes(_ b: [UInt8]) -> UUID {
    UUID(uuid: (b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
                b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]))
}

/// The 16 raw bytes of a UUID, in order.
private func uuidBytes(_ id: UUID) -> [UInt8] {
    withUnsafeBytes(of: id.uuid) { Array($0) }
}

/// Loads and parses Tests/Fixtures/hamming_nn_vectors.txt. The path is relative to this source
/// file, so it resolves the same way from any working directory. A missing file throws.
private func loadFixtureCases() throws -> [HammingNNFixtureCase] {
    let url = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent() // Tests/SubstrateKernelTests
        .deletingLastPathComponent() // Tests
        .appendingPathComponent("Fixtures/hamming_nn_vectors.txt")
    let text = try String(contentsOf: url, encoding: .utf8)

    var cases: [HammingNNFixtureCase] = []
    var open: HammingNNFixtureCase?
    for (index, rawLine) in text.split(separator: "\n", omittingEmptySubsequences: true).enumerated() {
        let line = String(rawLine)
        if line.hasPrefix("#") { continue }
        let lineNumber = index + 1
        let parts = line.split(separator: " ", omittingEmptySubsequences: false).map(String.init)
        switch parts.first {
        case "case":
            guard open == nil, parts.count == 5,
                  let anchor = hexToBytes(parts[2], count: 32),
                  let mask = UInt8(parts[3]),
                  let k = Int(parts[4])
            else { throw HammingNNFixtureError.malformed(line: lineNumber, text: line) }
            open = HammingNNFixtureCase(id: parts[1], anchor: anchor, blocksMask: mask, k: k)
        case "c":
            guard var current = open, parts.count == 3,
                  let id = hexToBytes(parts[1], count: 16),
                  let fingerprint = hexToBytes(parts[2], count: 32)
            else { throw HammingNNFixtureError.malformed(line: lineNumber, text: line) }
            current.cohort.append((id: id, fingerprint: fingerprint))
            open = current
        case "h":
            guard var current = open, parts.count == 3,
                  let id = hexToBytes(parts[1], count: 16),
                  let distance = Int(parts[2])
            else { throw HammingNNFixtureError.malformed(line: lineNumber, text: line) }
            current.hits.append((id: id, distance: distance))
            open = current
        case "end":
            guard let current = open, parts.count == 1 else {
                throw HammingNNFixtureError.malformed(line: lineNumber, text: line)
            }
            cases.append(current)
            open = nil
        default:
            throw HammingNNFixtureError.malformed(line: lineNumber, text: line)
        }
    }
    if let unfinished = open {
        throw HammingNNFixtureError.unterminated(caseID: unfinished.id)
    }
    return cases
}

/// Runs HammingNN.topK for one fixture case, with the case's own k and blocks mask.
private func runTopK(_ c: HammingNNFixtureCase) -> [HammingNNHit] {
    let candidates = c.cohort.map { (uuidFromBytes($0.id), fingerprintFromWire($0.fingerprint)) }
    return HammingNN.topK(
        anchor: fingerprintFromWire(c.anchor),
        candidates: candidates,
        k: c.k,
        blocks: BlockMask(rawValue: c.blocksMask)
    )
}

/// CRC-32/ISO-HDLC (reflected polynomial 0xEDB88320, initial and final XOR 0xFFFFFFFF), the same
/// CRC that zlib.crc32 computes. Written out here so the test has no dependency beyond the standard library.
private func crc32ISOHDLC(_ bytes: [UInt8]) -> UInt32 {
    var table = [UInt32](repeating: 0, count: 256)
    for i in 0..<256 {
        var c = UInt32(i)
        for _ in 0..<8 {
            c = (c & 1) != 0 ? (0xEDB8_8320 ^ (c >> 1)) : (c >> 1)
        }
        table[i] = c
    }
    var crc: UInt32 = 0xFFFF_FFFF
    for b in bytes {
        crc = table[Int((crc ^ UInt32(b)) & 0xFF)] ^ (crc >> 8)
    }
    return crc ^ 0xFFFF_FFFF
}

@Suite("HammingNN conformance vectors (harness hamming_nn, shared with Rust)")
struct HammingNNConformanceVectorTests {

    /// Numeric CRC-32/ISO-HDLC of the serialized hits of all fixture cases, in case order.
    /// The harness stores the same CRC as the hex text 0xeac615f1, which is its u32
    /// little-endian bytes. The numeric value is 0xf115c6ea.
    static let expectedSerializationCRC32: UInt32 = 0xf115c6ea

    @Test("hamming_nn fixture: HammingNN.topK hits equal the harness expected hits for every case")
    func topKMatchesExpectedHitsPerCase() throws {
        let cases = try loadFixtureCases()
        #expect(cases.count == 32, "fixture must hold the 32 harness cases, found \(cases.count)")
        for c in cases {
            let actual = runTopK(c).map { "\(hexLowercase(uuidBytes($0.rowID))) \($0.distance)" }
            let expected = c.hits.map { "\(hexLowercase($0.id)) \($0.distance)" }
            #expect(actual == expected, "case \(c.id): topK hits differ from the harness expected hits")
        }
    }

    @Test("hamming_nn fixture: CRC-32 of the serialized hits equals the harness output_crc32")
    func serializedHitsCRCMatchesHarness() throws {
        let cases = try loadFixtureCases()
        var serialized: [UInt8] = []
        for c in cases {
            for hit in runTopK(c) {
                serialized += uuidBytes(hit.rowID)
                let d = UInt32(hit.distance)
                serialized += [UInt8(d & 0xFF), UInt8((d >> 8) & 0xFF),
                               UInt8((d >> 16) & 0xFF), UInt8((d >> 24) & 0xFF)]
            }
        }
        // 32 cases of 16 hits each, 20 bytes per hit (16 id bytes plus a u32 distance).
        #expect(serialized.count == 10_240, "serialized hit stream must be 10240 bytes")
        let crc = crc32ISOHDLC(serialized)
        #expect(crc == Self.expectedSerializationCRC32,
                "CRC-32 of serialized hits is 0x\(String(format: "%08x", crc)), expected 0x\(String(format: "%08x", Self.expectedSerializationCRC32))")
    }
}
