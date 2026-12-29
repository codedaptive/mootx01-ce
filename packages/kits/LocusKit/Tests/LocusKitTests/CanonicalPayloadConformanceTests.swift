import Foundation
import Testing
@testable import LocusKit
import PersistenceKit

/// The stored `kg_fact_canonical_values.canonical_payload` format, pinned by the
/// shared vector `Tests/Conformance/canonical_payload_v1.json`. Both ports encode
/// each case to the vector's exact bytes, decode them, and agree on the `rejected`
/// and `accepted` tables.
@Suite("Canonical payload conformance", .scratchDirectory)
struct CanonicalPayloadConformanceTests {
    struct Vector: Decodable {
        struct Case: Decodable {
            let name: String
            let payload: String
            let legacyRust: String
        }
        struct Rejected: Decodable {
            let name: String
            let payload: String
            /// Byte-level rows (a byte-order mark, UTF-16, a raw NUL, invalid UTF-8).
            let payloadHex: String?
            var bytes: Data {
                guard let hex = payloadHex else { return Data(payload.utf8) }
                let digits = Array(hex.utf8)
                return Data(stride(from: 0, to: digits.count, by: 2).map {
                    UInt8(String(decoding: digits[$0..<$0 + 2], as: UTF8.self), radix: 16)!
                })
            }
        }
        struct Accepted: Decodable {
            let name: String
            let payload: String
            let decodesAs: String
        }
        struct AcceptedEarlier: Decodable {
            let name: String
            let payload: String
            let convertsTo: String
        }
        struct DoubleText: Decodable {
            let literal: String
            let swift: String
        }
        let format: String
        let cases: [Case]
        let rejected: [Rejected]
        let accepted: [Accepted]
        let acceptedEarlier: [AcceptedEarlier]
        let doubleText: [DoubleText]
    }

    static func vector() throws -> Vector {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("Conformance/canonical_payload_v1.json")
        return try JSONDecoder().decode(Vector.self, from: Data(contentsOf: url))
    }

    @Test func everyCaseEncodesToTheVectorBytesAndDecodes() throws {
        let vector = try Self.vector()
        #expect(vector.format == "kg-fact-canonical-payload-v1")
        #expect(vector.cases.count == 12)
        for item in vector.cases {
            let value = try #require(FactCanonicalValueStore.decodePayload(Data(item.payload.utf8)), "\(item.name)")
            let encoded = try FactCanonicalValueStore.encodedPayload(value)
            #expect(String(decoding: encoded, as: UTF8.self) == item.payload, "\(item.name)")
        }
    }

    /// Pins the double text `JSONEncoder` writes for each value; the template
    /// payload's confidences are written in that form.
    @Test func doubleTextIsWhatJSONEncoderWrites() throws {
        let table = try Self.vector().doubleText
        #expect(table.count >= 10)
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys, .withoutEscapingSlashes]
        for row in table {
            let value = try #require(Double(row.literal))
            let written = String(decoding: try encoder.encode([value]), as: UTF8.self)
            #expect(written == "[\(row.swift)]", "\(row.literal)")
        }
    }

    @Test func theVectorCoversEveryAssertionKindValueTypeAndPrecision() throws {
        let values = try Self.vector().cases.compactMap { FactCanonicalValueStore.decodePayload(Data($0.payload.utf8)) }
        #expect(values.count == 12)
        #expect(Set(values.map(\.assertionKind.rawValue)) == [0, 1, 2, 3])
        #expect(Set(values.map(\.valueType.rawValue)) == ["text", "date"])
        #expect(Set(values.compactMap(\.temporalPrecision?.rawValue))
                == ["day", "minute", "second", "monthDay", "month", "year"])
        #expect(values.contains { $0.templatePayload != nil })
        #expect(values.contains { $0.sourceAttributionProof != nil })
    }

    /// Each case's retired-format payload is refused by the shared decoder and
    /// converts to exactly the case's value.
    @Test func everyLegacyRustCaseConvertsToTheCaseValue() throws {
        for item in try Self.vector().cases {
            let bytes = Data(item.legacyRust.utf8)
            #expect(FactCanonicalValueStore.decodePayload(bytes) == nil, "\(item.name)")
            #expect(FactCanonicalValueStore.earlierRustPayloadValue(bytes)
                    == FactCanonicalValueStore.decodePayload(Data(item.payload.utf8)), "\(item.name)")
        }
        guard case .canonicalPayloadNeedsUpgrade(let message) = FactQueryError.unconvertedCanonicalPayload else {
            Issue.record("wrong case"); return
        }
        #expect(message == "a canonical fact value is stored in the retired Rust payload format; run `mootx01 upgrade` to convert it")
    }

    /// Neither a shared-format value nor a convertible legacy row.
    @Test func rejectedPayloadsAreNeitherFormat() throws {
        let table = try Self.vector().rejected
        #expect(table.count >= 81)
        for row in table {
            let bytes = row.bytes
            #expect(FactCanonicalValueStore.decodePayload(bytes) == nil, "\(row.name)")
            #expect(FactCanonicalValueStore.earlierRustPayloadValue(bytes) == nil, "\(row.name)")
        }
        #expect(FactCanonicalValueStore.decodePayload(Data("not json".utf8)) == nil)
    }

    /// Variant bytes that decode to a case's value; re-encoding gives the case's bytes.
    @Test func acceptedPayloadsDecodeToTheNamedCase() throws {
        let vector = try Self.vector()
        for row in vector.accepted {
            let item = try #require(vector.cases.first { $0.name == row.decodesAs })
            let value = try #require(FactCanonicalValueStore.decodePayload(Data(row.payload.utf8)), "\(row.name)")
            #expect(value == FactCanonicalValueStore.decodePayload(Data(item.payload.utf8)), "\(row.name)")
            #expect(String(decoding: try FactCanonicalValueStore.encodedPayload(value), as: UTF8.self) == item.payload, "\(row.name)")
        }
    }

    /// Legacy-format variants that convert to a case's value. A decoy key the
    /// legacy decoder never binds changes nothing.
    @Test func acceptedEarlierPayloadsConvertToTheNamedCase() throws {
        let vector = try Self.vector()
        #expect(vector.acceptedEarlier.count >= 2)
        for row in vector.acceptedEarlier {
            let item = try #require(vector.cases.first { $0.name == row.convertsTo })
            #expect(FactCanonicalValueStore.earlierRustPayloadValue(Data(row.payload.utf8))
                    == FactCanonicalValueStore.decodePayload(Data(item.payload.utf8)), "\(row.name)")
        }
    }

    /// The store writes the vector bytes and reads them back. A convertible
    /// legacy-format row with matching columns is the upgrade error; a
    /// rejected row, or a convertible one whose columns disagree, is skipped.
    @Test func theStoreWritesTheVectorBytesAndRefusesOnlyConvertibleLegacyRows() async throws {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        try await storage.open(schema: FactCanonicalValueStore.schemaDeclaration)
        let vector = try Self.vector()
        var expected: [String: KGFactCanonicalValue] = [:]
        for item in vector.cases {
            let value = try #require(FactCanonicalValueStore.decodePayload(Data(item.payload.utf8)))
            try await FactCanonicalValueStore.insert(value, factID: item.name, rowStore: storage.rowStore)
            expected[item.name] = value
        }
        for item in vector.cases {
            let row = try #require(try await storage.rowStore.query(table: "kg_fact_canonical_values",
                where: .eq(Column(table: "kg_fact_canonical_values", name: "fact_id"), .text(item.name)),
                orderBy: [], limit: 1, offset: nil).first)
            let stored: Data
            switch row["canonical_payload"] {
            case .json(let value)?, .blob(let value)?: stored = value
            default: Issue.record("no payload for \(item.name)"); continue
            }
            #expect(String(decoding: stored, as: UTF8.self) == item.payload, "\(item.name)")
        }
        #expect(try await FactCanonicalValueStore.values(factIDs: Array(expected.keys), rowStore: storage.rowStore) == expected)

        func setPayload(_ factID: String, _ payload: String, normalizedValue: String? = nil) async throws {
            var values: [String: TypedValue] = ["canonical_payload": .json(Data(payload.utf8))]
            if let normalizedValue { values["normalized_value"] = .text(normalizedValue) }
            _ = try await storage.rowStore.update(table: "kg_fact_canonical_values", values: values,
                where: .eq(Column(table: "kg_fact_canonical_values", name: "fact_id"), .text(factID)))
        }
        let first = vector.cases[0], second = vector.cases[1]
        // Rejected bytes are skipped: the read succeeds without that row.
        try await setPayload(first.name, vector.rejected[0].payload)
        let rejectedName = try #require(vector.rejected.first { $0.name == "earlier-unknown-assertion" })
        try await setPayload(second.name, rejectedName.payload)
        let skipped = try await FactCanonicalValueStore.values(factIDs: [first.name, second.name], rowStore: storage.rowStore)
        #expect(skipped.isEmpty)
        // A convertible row whose columns disagree with it is skipped too.
        try await setPayload(first.name, first.legacyRust, normalizedValue: "something else")
        #expect(try await FactCanonicalValueStore.values(factIDs: [first.name], rowStore: storage.rowStore).isEmpty)
        // Keeps the byte comparison of columns, not canonical equivalence: an NFD
        // payload under an NFC column is skipped, shared-format or legacy alike.
        let nfd = first.payload.replacingOccurrences(of: "\"acme\"", with: "\"cafe\u{301}\"")
        try await setPayload(first.name, nfd, normalizedValue: "caf\u{e9}")
        #expect(try await FactCanonicalValueStore.values(factIDs: [first.name], rowStore: storage.rowStore).isEmpty)
        let nfdEarlier = first.legacyRust.replacingOccurrences(of: "\"acme\"", with: "\"cafe\u{301}\"")
        try await setPayload(first.name, nfdEarlier, normalizedValue: "caf\u{e9}")
        #expect(try await FactCanonicalValueStore.values(factIDs: [first.name], rowStore: storage.rowStore).isEmpty)
        // A temporal precision column that disagrees is skipped too.
        let dated = vector.cases[2]
        _ = try await storage.rowStore.update(table: "kg_fact_canonical_values", values: ["temporal_precision": .text("year")],
            where: .eq(Column(table: "kg_fact_canonical_values", name: "fact_id"), .text(dated.name)))
        #expect(try await FactCanonicalValueStore.values(factIDs: [dated.name], rowStore: storage.rowStore).isEmpty)
        try await setPayload(dated.name, dated.legacyRust)
        #expect(try await FactCanonicalValueStore.values(factIDs: [dated.name], rowStore: storage.rowStore).isEmpty)
        // A convertible row with matching columns is the upgrade error.
        try await setPayload(first.name, first.legacyRust, normalizedValue: "acme")
        await #expect(throws: FactQueryError.unconvertedCanonicalPayload) {
            _ = try await FactCanonicalValueStore.values(factIDs: [first.name], rowStore: storage.rowStore)
        }
    }

    /// A template payload confidence outside [0, 1] is neither written nor
    /// read: `encodedPayload` refuses it, and a stored row carrying one, with
    /// matching columns, is skipped by `values`. Both ends of the range are kept.
    @Test func outOfRangeConfidencesAreNeitherWrittenNorRead() async throws {
        let vector = try Self.vector()
        let item = try #require(vector.cases.first { $0.name == "template-confidences" })
        let value = try #require(FactCanonicalValueStore.decodePayload(Data(item.payload.utf8)))
        let template = try #require(value.templatePayload)
        func with(confidence: Double?, finder: Double?) -> KGFactCanonicalValue {
            KGFactCanonicalValue(catalogID: value.catalogID, catalogDigest: value.catalogDigest, shapeID: value.shapeID,
                predicateID: value.predicateID, valueType: value.valueType, normalizedValue: value.normalizedValue,
                temporalPrecision: value.temporalPrecision, assertionKind: value.assertionKind, polarity: value.polarity,
                modality: value.modality, attribution: value.attribution, payloadVersion: value.payloadVersion,
                sourceAttributionProof: value.sourceAttributionProof,
                templatePayload: KGFactTemplatePayload(template: template.template, variant: template.variant,
                    parent: template.parent, fields: template.fields, conversationDate: template.conversationDate,
                    speaker: template.speaker, sourceRowID: template.sourceRowID, libraryDigest: template.libraryDigest,
                    bit: template.bit, confidence: confidence, finderConfidence: finder))
        }
        for (confidence, finder) in [(1.0000000000000002, 0.5), (-0.25, 0.5), (1e308, 0.5), (0.5, 1.5), (0.5, -1e-05),
                                     (Double.nan, 0.5), (0.5, Double.infinity)] {
            #expect(throws: FactQueryError.self, "\(confidence) \(finder)") {
                _ = try FactCanonicalValueStore.encodedPayload(with(confidence: confidence, finder: finder))
            }
        }
        for (confidence, finder) in [(0.0, 1.0), (1.0, 0.0), (nil, nil), (nil, 0.25)] as [(Double?, Double?)] {
            let bounded = with(confidence: confidence, finder: finder)
            #expect(FactCanonicalValueStore.decodePayload(try FactCanonicalValueStore.encodedPayload(bounded)) == bounded)
        }

        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        try await storage.open(schema: FactCanonicalValueStore.schemaDeclaration)
        try await FactCanonicalValueStore.insert(value, factID: item.name, rowStore: storage.rowStore)
        #expect(try await FactCanonicalValueStore.values(factIDs: [item.name], rowStore: storage.rowStore) == [item.name: value])
        let above = try #require(vector.rejected.first { $0.name == "confidence-above-one" })
        _ = try await storage.rowStore.update(table: "kg_fact_canonical_values",
            values: ["canonical_payload": .json(Data(above.payload.utf8))],
            where: .eq(Column(table: "kg_fact_canonical_values", name: "fact_id"), .text(item.name)))
        #expect(try await FactCanonicalValueStore.values(factIDs: [item.name], rowStore: storage.rowStore).isEmpty)
    }
}
