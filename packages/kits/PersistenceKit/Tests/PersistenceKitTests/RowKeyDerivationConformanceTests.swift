// RowKeyDerivationConformanceTests.swift
//
// The row-values→rowKey minting seam.
//
// FederationJSONConformanceTests (ConvergenceKit) covers the SyncRecord wire format,
// but its vectors start from a `SyncRecord` with `rowKey` already set. The seam that
// mints `rowKey` from raw row values (`RowKeyDerivation.deterministicRowKey`, called
// from InMemoryStorage.resolveOrAllocateKey, SQLiteBackend.extractRowKey and the
// PostgreSQL backend) is what this file pins.
//
// These tests close that gap: they feed RAW STRING PK VALUES through
// `RowKeyDerivation.deterministicRowKey(from:)` and assert against a fixed
// vector set. The SAME vector set (same input strings, same expected
// output UUIDs) is the cross-language gate, not self-consistency within one language.

import Testing
import Foundation
@testable import PersistenceKit
import SubstrateTypes

@Suite("RowKeyDerivation conformance: row values mint the RowKey")
struct RowKeyDerivationConformanceTests {

    // MARK: - UUID-shaped input: parses directly

    @Test("a UUID-shaped string parses directly to that UUID")
    func uuidShapedStringParsesDirectly() {
        let id = UUID(uuidString: "E621E1F8-C36C-495A-93FC-0C247A3E6E5F")!
        #expect(RowKeyDerivation.deterministicRowKey(from: id.uuidString) == id)
    }

    @Test("a lowercase UUID-shaped string parses to the same UUID as uppercase")
    func lowercaseUUIDStringParsesSameAsUppercase() {
        let lower = "e621e1f8-c36c-495a-93fc-0c247a3e6e5f"
        let upper = "E621E1F8-C36C-495A-93FC-0C247A3E6E5F"
        #expect(RowKeyDerivation.deterministicRowKey(from: lower) == RowKeyDerivation.deterministicRowKey(from: upper))
    }

    // MARK: - Non-UUID input: SHA-256 derivation, deterministic and stable

    @Test("the same non-UUID string always derives the same UUID")
    func sameNonUUIDStringDerivesSameUUID() {
        let a = RowKeyDerivation.deterministicRowKey(from: "widget-alpha")
        let b = RowKeyDerivation.deterministicRowKey(from: "widget-alpha")
        #expect(a == b)
    }

    @Test("different non-UUID strings derive different UUIDs")
    func differentNonUUIDStringsDeriveDifferentUUIDs() {
        let a = RowKeyDerivation.deterministicRowKey(from: "widget-alpha")
        let b = RowKeyDerivation.deterministicRowKey(from: "widget-beta")
        #expect(a != b)
    }

    /// SHARED VECTOR — this exact (input, expected output) pair is the conformance
    /// gate for the minting seam. If the derivation algorithm (SHA-256 primitive,
    /// version/variant bit placement) changes, this test fails.
    @Test("shared vector: 'widget-alpha' derives the fixed cross-language UUID")
    func sharedVectorWidgetAlpha() {
        let derived = RowKeyDerivation.deterministicRowKey(from: "widget-alpha")
        #expect(derived.uuidString == "5653F1D5-D5DE-5B4F-A820-E6BA150A14E2")
    }

    /// SHARED VECTORS — compositeRowKey encoding v1 (V1-V7, and V5's `.null`
    /// form). The Rust port asserts the same literals.
    static let compositeVectors: [(String, [String], [String: TypedValue], String)] = [
        ("V1", ["a", "b"], ["a": .text("a:b"), "b": .text("c")], "f034aecf-4a88-53b0-ab87-312a99011d76"),
        ("V2", ["a", "b"], ["a": .text("a"), "b": .text("b:c")], "7d3c3c19-8765-56ba-a329-ae829c64183d"),
        ("V3", ["a", "b"], ["a": .int(1), "b": .text("x")], "85a52f05-7496-5151-9298-78a7e5fa6bdc"),
        ("V4", ["a", "b"], ["a": .text("1"), "b": .text("x")], "9fae755d-a925-57f5-a327-5aed0853fd63"),
        ("V5 absent", ["a", "b"], ["a": .text("x")], "f472e2de-1167-5070-aee9-e2200579ab2c"),
        ("V5 null", ["a", "b"], ["a": .text("x"), "b": .null], "f472e2de-1167-5070-aee9-e2200579ab2c"),
        ("V6", (0...12).map { String(format: "c%02d", $0) }, [
            "c00": .null, "c01": .bool(true), "c02": .int(-2), "c03": .bitmap(5), "c04": .float(1.5),
            "c05": .text("é"), "c06": .blob(Data([0x00, 0xFF])),
            "c07": .uuid(UUID(uuidString: "00112233-4455-6677-8899-AABBCCDDEEFF")!),
            "c08": .timestamp(Date(timeIntervalSince1970: 1_700_000_000.123)),
            "c09": .json(Data("{\"k\":1}".utf8)),
            "c10": .hlc(HLC(physicalTime: 1_700_000_000_123, logicalCount: 7, nodeID: 3)),
            "c11": .fingerprint(Fingerprint256(block0: 1, block1: 2, block2: 3, block3: 4)),
            "c12": .array([.int(1), .text("z")]),
        ], "0109efb7-da05-5c36-8271-b9bca25f0946"),
        // V7 pins the clamp: out-of-range timestamps derive the key of the bounds.
        ("V7 clamped", ["a", "b"], [
            "a": .timestamp(Date(timeIntervalSince1970: 1e12)), "b": .timestamp(Date(timeIntervalSince1970: -1e12)),
        ], "7ce471ce-9dc1-5ecc-9fee-bb48274e4b96"),
        ("V7 bounds", ["a", "b"], [
            "a": .timestamp(Date(timeIntervalSince1970: 253_402_300_799.999)),
            "b": .timestamp(Date(timeIntervalSince1970: -62_135_596_800)),
        ], "7ce471ce-9dc1-5ecc-9fee-bb48274e4b96"),
    ]

    @Test("shared vectors: compositeRowKey derives the fixed cross-language UUIDs")
    func sharedVectorCompositeRowKey() {
        #expect(ISO8601.epochMilliseconds(from: Date(timeIntervalSince1970: 1_700_000_000.123)) == 1_700_000_000_123,
                "V6's timestamp is written as this millisecond")
        #expect(ISO8601.epochMilliseconds(from: Date(timeIntervalSince1970: 253_402_300_799.999)) == 253_402_300_799_999,
                "V7 bounds' a is the maximum millisecond")
        #expect(ISO8601.epochMilliseconds(from: Date(timeIntervalSince1970: -62_135_596_800)) == -62_135_596_800_000,
                "V7 bounds' b is the minimum millisecond")
        for (name, primaryKey, values, expected) in Self.compositeVectors {
            #expect(RowKeyDerivation.compositeRowKey(primaryKey: primaryKey, values: values) == UUID(uuidString: expected),
                    "\(name)")
        }
    }

    /// SHARED VECTORS — integerRowKey encoding v1, computed outside the code
    /// (Python hashlib). The Rust port asserts the same literals.
    @Test("shared vectors: integerRowKey derives the fixed cross-language UUIDs", arguments: [
        (Int64(0), "5ed36dbb-cb13-5a7f-9d8c-995fc7a882ea"),
        (Int64(1), "24645161-17d4-5be8-bc7b-3721c9a75bc5"),
        (Int64(-1), "2506ca0c-6230-5fc6-bab0-735ca1f709a4"),
        (Int64(42), "052187c2-1ba7-5b50-95dd-f38323c2229a"),
        (Int64.min, "4a919fb4-3264-59f9-b57d-5c9439bb7213"),
        (Int64.max, "689af5fc-c45f-595b-965c-ae839ec6010d"),
    ])
    func sharedVectorIntegerRowKey(_ vector: (Int64, String)) {
        #expect(RowKeyDerivation.integerRowKey(vector.0) == UUID(uuidString: vector.1), "\(vector.0)")
    }

    /// SHARED VECTOR — the supersedes tunnel-id string.
    /// Same string LocusKit's own tunnel-id pattern already uses
    /// (`DrawerStore+Capture.swift:109`, `id: "supersedes:\(d.id):\(priorID)"`),
    /// chosen so this vector exercises a realistic non-UUID id shape.
    @Test("shared vector: a colon-delimited slug string derives the fixed cross-language UUID")
    func sharedVectorSupersedesSlug() {
        let derived = RowKeyDerivation.deterministicRowKey(from: "supersedes:abc:def")
        #expect(derived.uuidString == "6EF50667-202D-5EAD-B435-0F49A7C45C0C")
    }

    @Test("id spellings from text vectors", arguments: [
        ("0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d", ["0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d", "0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D"]),
        ("0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D", ["0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D", "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d"]),
        ("0a1B2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d", ["0a1B2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d", "0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D", "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d"]),
        ("Room-A", ["Room-A"]),
        ("0a1b2c3d4e5f4a6b8c7d9e0f1a2b3c4d", ["0a1b2c3d4e5f4a6b8c7d9e0f1a2b3c4d"]),
        ("0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d\u{0}", ["0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d\u{0}"]),
        ("0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d\u{0}junk", ["0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d\u{0}junk"]),
        ("00000000-0000-4000-8000-000000000001", ["00000000-0000-4000-8000-000000000001"]),
    ])
    func idSpellingsFromTextVectors(_ vector: (String, [String])) {
        #expect(RowKeyDerivation.idSpellings(fromText: vector.0) == vector.1)
    }

    // MARK: - Accepted UUID text (LOCUSKIT_SPEC B-7c, p2 R-UUID-PARSE A)

    static let hyphenated = "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D"

    /// SHARED VECTOR — the simple, braced and urn forms of `hyphenated`, and
    /// `hyphenated` followed by NUL and a tail, are not UUID text: each derives by
    /// SHA-256.
    static let nonHyphenated: [(String, String)] = [
        ("a1b2c3d4e5f64a7b8c9d0e1f2a3b4c5d", "3523A896-09BB-59D5-936A-0A2E30843771"),
        ("{a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d}", "11151389-2F18-5C58-9709-F301CCD7C8D3"),
        ("urn:uuid:a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d", "7A9B6C05-52BA-5E97-8366-6761E652F7E0"),
        ("A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D\u{0}x", "5ADDF7FF-9AB5-5445-9A0B-A46BD5FCE7BC"),
    ]

    @Test("uuid(fromText:) accepts only the 36-byte hyphenated form, either case")
    func uuidFromTextAcceptsOnlyTheHyphenatedForm() throws {
        let id = try #require(UUID(uuidString: Self.hyphenated))
        #expect(RowKeyDerivation.uuid(fromText: Self.hyphenated) == id)
        #expect(RowKeyDerivation.uuid(fromText: Self.hyphenated.lowercased()) == id)
        for (text, _) in Self.nonHyphenated {
            #expect(RowKeyDerivation.uuid(fromText: text) == nil, "\(text.debugDescription) is refused")
        }
        #expect(RowKeyDerivation.uuid(fromText: "") == nil)
        // Why the length check: Foundation alone reads the NUL-tailed text as
        // the UUID before the NUL.
        #expect(UUID(uuidString: Self.nonHyphenated[3].0) == id)
    }

    @Test("shared vector: the non-hyphenated forms derive the fixed cross-language UUIDs")
    func sharedVectorNonHyphenatedForms() throws {
        let id = try #require(UUID(uuidString: Self.hyphenated))
        #expect(RowKeyDerivation.deterministicRowKey(from: Self.hyphenated.lowercased()) == id)
        for (text, expected) in Self.nonHyphenated {
            let key = RowKeyDerivation.deterministicRowKey(from: text)
            #expect(key != id, "\(text.debugDescription) is not UUID text")
            #expect(key.uuidString == expected, "\(text.debugDescription) derives by SHA-256")
        }
    }

    // MARK: - Version/variant bits (UUIDv5-style, per the derivation algorithm)

    @Test("a derived (non-UUID-parse) UUID carries version nibble 5")
    func derivedUUIDHasVersionNibbleFive() {
        let derived = RowKeyDerivation.deterministicRowKey(from: "not-a-uuid-at-all")
        let bytes = withUnsafeBytes(of: derived.uuid) { Array($0) }
        #expect((bytes[6] & 0xF0) == 0x50, "version nibble (byte 6 high nibble) must be 5")
        #expect((bytes[8] & 0xC0) == 0x80, "variant bits (byte 8 high 2 bits) must be 10")
    }

    // MARK: - Full resolver-cell parity across backends (InMemory + SQLite)
    // See RowKeyDerivationCrossBackendMoneyTests.swift (PersistenceKitInMemoryTests
    // / PersistenceKitSQLiteTests) for the end-to-end "two independent storage
    // instances resolve the SAME internal RowKey" proof, per backend.
}
