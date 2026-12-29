import Foundation
import Testing
import FactExtractionKit

/// ADR-037 conformance: the shared `template_bits_v1.json` vector pins the
/// taxonomy-v2 template-to-bit table, load-time bit validation and the check
/// against an estate's recorded bits. The Rust port reads the same file
/// (`rust/tests/template_bits_conformance.rs`).
@Suite struct TemplateBitsConformanceTests {
    struct Vector: Decodable {
        struct Entry: Decodable { let template: String; let bit: Int }
        struct Refusal: Decodable {
            let `case`: String
            let template: String?, bit: Int?, templates: [String]?
            let recordedBit: Int?, libraryBit: Int?
            let recordedTemplate: String?, libraryTemplate: String?
        }
        struct LibraryCase: Decodable { let name: String; let definitions: [[Pair]]; let error: Refusal? }
        struct RecordedCase: Decodable {
            let name: String; let recorded: [String: Int]; let library: [[Pair]]; let error: Refusal?
        }
        let templates: [Entry]
        let library_cases: [LibraryCase]
        let recorded_cases: [RecordedCase]
    }
    /// One `[template, bit]` element: a string or an integer.
    enum Pair: Decodable {
        case name(String), bit(Int)
        init(from decoder: any Decoder) throws {
            let c = try decoder.singleValueContainer()
            if let v = try? c.decode(Int.self) { self = .bit(v) } else { self = .name(try c.decode(String.self)) }
        }
    }

    static func vector() throws -> Vector {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Conformance/template_bits_v1.json")
        return try JSONDecoder().decode(Vector.self, from: Data(contentsOf: url))
    }

    /// The minimal valid projection block for `definition`: the factoid's
    /// subject, then `other_fact` its value.
    static var projection: [String: Any] { ["subject": ["subject"], "predicates": [["predicate": "other_fact", "object": "value"]]] }
    /// The factoid slots every minimal definition carries (contract 2.0.0 C1b).
    static let factoidFields = ["subject", "value", "qualifier"]

    /// A minimal valid definition carrying `bit`, built through the wire form
    /// so the required `bit` key is exercised by the decoder.
    static func definition(_ template: String, bit: Int) throws -> FactTemplateDefinition {
        let object: [String: Any] = ["schema_version": 2, "template": template, "parent": "Test", "shape": "factoid", "bit": bit,
            "fields": factoidFields, "field_types": Dictionary(uniqueKeysWithValues: factoidFields.map { ($0, "string") }),
            "required_fields": ["subject", "value"], "variants": [String: Any](), "slot_map": [String: Any](),
            "fixed": [String: Any](), "extras": [String](), "projection": projection]
        return try JSONDecoder().decode(FactTemplateDefinition.self, from: JSONSerialization.data(withJSONObject: object))
    }

    static func definitions(_ pairs: [[Pair]]) throws -> [FactTemplateDefinition] {
        try pairs.map { pair in
            guard case .name(let name) = pair[0], case .bit(let bit) = pair[1] else { throw FactTemplateLibraryError.invalidLibrary("bad vector pair") }
            return try definition(name, bit: bit)
        }
    }

    static func expected(_ refusal: Vector.Refusal) -> FactTemplateLibraryError {
        switch refusal.case {
        case "invalidBit": .invalidBit(template: refusal.template!, bit: refusal.bit!)
        case "duplicateBit": .duplicateBit(bit: refusal.bit!, templates: refusal.templates!)
        case "reassignedBit": .reassignedBit(template: refusal.template!, recordedBit: refusal.recordedBit!, libraryBit: refusal.libraryBit!)
        case "bitHeldByAnotherTemplate": .bitHeldByAnotherTemplate(bit: refusal.bit!, recordedTemplate: refusal.recordedTemplate!, libraryTemplate: refusal.libraryTemplate!)
        default: .invalidLibrary(refusal.case)
        }
    }

    @Test func taxonomyTableIsThirtyFourUniqueBitsFromZero() throws {
        let table = try Self.vector().templates
        #expect(table.count == 34)
        #expect(table.map(\.bit) == Array(0..<34))
        #expect(Set(table.map(\.template)).count == 34)
        let library = try FactTemplateLibrary(definitions: table.map { try Self.definition($0.template, bit: $0.bit) }, digest: "taxonomy-v2")
        #expect(library.templateBits == Dictionary(uniqueKeysWithValues: table.map { ($0.template, $0.bit) }))
    }

    @Test func libraryBitValidationMatchesVector() throws {
        for item in try Self.vector().library_cases {
            let definitions = try Self.definitions(item.definitions)
            if let refusal = item.error {
                #expect(throws: Self.expected(refusal), "\(item.name)") { try FactTemplateLibrary(definitions: definitions, digest: "vector") }
            } else {
                let library = try FactTemplateLibrary(definitions: definitions, digest: "vector")
                #expect(library.templateBits.count == definitions.count, "\(item.name)")
            }
        }
    }

    @Test func recordedBitCheckMatchesVector() throws {
        for item in try Self.vector().recorded_cases {
            let library = try FactTemplateLibrary(definitions: Self.definitions(item.library), digest: "vector")
            if let refusal = item.error {
                #expect(throws: Self.expected(refusal), "\(item.name)") { try library.validate(recordedBits: item.recorded) }
            } else {
                try library.validate(recordedBits: item.recorded)
            }
        }
    }

    @Test func definitionWithoutBitRefusesTheLibraryDirectory() throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent("template-bits-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let object: [String: Any] = ["schema_version": 2, "template": "age", "parent": "Test", "shape": "factoid",
            "fields": Self.factoidFields, "field_types": Dictionary(uniqueKeysWithValues: Self.factoidFields.map { ($0, "string") }),
            "required_fields": ["subject", "value"], "variants": [String: Any](), "slot_map": [String: Any](),
            "fixed": [String: Any](), "extras": [String](), "projection": Self.projection]
        try JSONSerialization.data(withJSONObject: object).write(to: directory.appendingPathComponent("age.json"))
        #expect { try FactTemplateLibrary(directory: directory, digest: "d") } throws: { error in
            if case FactTemplateLibraryError.invalidLibrary = error { return true } else { return false }
        }
    }

    @Test func payloadBitRoundTripsAndOmitsAbsentKey() throws {
        let payload = FactTemplatePayload(template: "age", variant: nil, parent: "Test", fields: ["subject": "Ann"],
            conversationDate: nil, speaker: nil, sourceRowID: "r#0", libraryDigest: "d", bit: 0)
        let encoded = try JSONEncoder().encode(payload)
        #expect(try JSONDecoder().decode(FactTemplatePayload.self, from: encoded).bit == 0)
        let legacy = FactTemplatePayload(template: "age", variant: nil, parent: "Test", fields: ["subject": "Ann"],
            conversationDate: nil, speaker: nil, sourceRowID: "r#0", libraryDigest: "d")
        let legacyJSON = try JSONSerialization.jsonObject(with: JSONEncoder().encode(legacy)) as! [String: Any]
        #expect(legacyJSON["bit"] == nil)
        #expect(try JSONDecoder().decode(FactTemplatePayload.self, from: JSONEncoder().encode(legacy)).bit == nil)
    }

    @Test func storageGuardRejectsAnOutOfRangeBit() throws {
        let source = "Ann works at Acme."
        let object: [String: Any] = ["schema_version": 2, "template": "occupation", "parent": "Routine Activities", "shape": "factoid", "bit": 9,
            "fields": Self.factoidFields, "field_types": Dictionary(uniqueKeysWithValues: Self.factoidFields.map { ($0, "string") }),
            "required_fields": ["subject", "value"], "variants": [String: Any](),
            "slot_map": ["subject": ["subject"], "value": ["role", "employer"], "qualifier": ["employer"]],
            "fixed": [String: Any](), "extras": [String](),
            "projection": ["subject": ["subject"], "predicates": [["predicate": "works_at", "object": "qualifier"], ["predicate": "has_role", "object": "value"]]]]
        let library = try FactTemplateLibrary(definitions: [JSONDecoder().decode(FactTemplateDefinition.self,
            from: JSONSerialization.data(withJSONObject: object))], digest: "d")
        for (bit, admitted) in [(9, true), (63, false), (-1, false)] {
            let payload = FactTemplatePayload(template: "occupation", variant: nil, parent: "Routine Activities",
                fields: ["subject": "Ann", "value": "Acme", "qualifier": "Acme"], conversationDate: nil, speaker: nil,
                sourceRowID: "r#0", libraryDigest: "d", bit: bit)
            let value = try #require(FactTemplateProjection.canonical(payload: payload, library: library))
            let projected = FactTemplateProjection.project(payload, library: library)
            let candidate = FactCandidate(subject: projected.subject, predicate: projected.predicate, object: projected.object,
                evidenceQuote: source, confidence: 0.5, assertionKind: .asserted)
            #expect(FactTemplateProjection.validate(candidate: candidate, value: value, source: source, library: library) == admitted, "bit \(bit)")
        }
    }
}
