import Foundation
import Testing
import FactExtractionKit

/// Contract 2.0.0 conformance (C1 v2 shapes, C1b, C15 v2): the shared
/// `template_projection_v2.json` vector pins how a filled v4 template becomes
/// the stored searchable triple (the template's `projection` block over its
/// slots, then today's text normalisation) and the load-time validation of a
/// schema_version 2 library: schema version, shape, fixed and slot maps, and the
/// projection block. The library is the 40 templates-v4 templates beside the
/// vector; the gold cases cover 39 of them, every template but `pattern`, which
/// the AI model lab added (lab commit e3bca4d) after the gold cases were picked.
/// The Rust port reads the same file
/// (`rust/tests/template_projection_conformance.rs`).
@Suite struct TemplateProjectionConformanceTests {
    struct Vector: Decodable {
        struct Triple: Decodable, Equatable { let subject: String; let predicate: String; let object: String }
        struct Case: Decodable { let name: String; let template: String; let fields: [String: String]; let expected: Triple }
        struct Refusal: Decodable {
            let `case`: String; let template: String?; let field: String?; let predicate: String?
            let slot: String?; let version: Int?; let versions: [Int]?
        }
        struct LibraryCase: Decodable { let name: String; let error: Refusal? }
        let templates_directory: String
        let library_digest: String
        let cases: [Case]
        let library_cases: [LibraryCase]
    }

    static let conformance = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
        .appendingPathComponent("Conformance")

    static func vector() throws -> Vector {
        try JSONDecoder().decode(Vector.self, from: Data(contentsOf: conformance.appendingPathComponent("template_projection_v2.json")))
    }

    static func library(_ vector: Vector) throws -> FactTemplateLibrary {
        try FactTemplateLibrary(directory: conformance.appendingPathComponent(vector.templates_directory), digest: vector.library_digest)
    }

    static func payload(_ item: Vector.Case, library: FactTemplateLibrary) -> FactTemplatePayload {
        FactTemplatePayload(template: item.template, variant: nil, parent: library.templates[item.template]!.parent,
            fields: item.fields, conversationDate: nil, speaker: nil, sourceRowID: "vector", libraryDigest: library.digest,
            bit: library.templates[item.template]!.bit)
    }

    /// The vector's template files as JSON objects, keyed by template name.
    static func templateObjects(_ vector: Vector) throws -> [String: [String: Any]] {
        let directory = conformance.appendingPathComponent(vector.templates_directory)
        var objects: [String: [String: Any]] = [:]
        for url in try FileManager.default.contentsOfDirectory(at: directory, includingPropertiesForKeys: nil) where url.pathExtension == "json" {
            let object = try #require(try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [String: Any])
            objects[try #require(object["template"] as? String)] = object
        }
        return objects
    }

    /// `edit` applied to the templates: template name (or "*") → keys to
    /// replace, JSON null removing the key.
    static func edited(_ objects: [String: [String: Any]], _ edit: [String: [String: Any]]) -> [String: [String: Any]] {
        var out = objects
        for (target, keys) in edit {
            for name in target == "*" ? Array(out.keys) : [target] {
                for (key, value) in keys { out[name]![key] = value is NSNull ? nil : value }
            }
        }
        return out
    }

    static func expected(_ refusal: Vector.Refusal) -> FactTemplateLibraryError {
        switch refusal.case {
        case "mixedSchemaVersions": .mixedSchemaVersions(versions: refusal.versions!)
        case "unsupportedSchemaVersion": .unsupportedSchemaVersion(template: refusal.template!, version: refusal.version!)
        case "shapeFields": .shapeFields(template: refusal.template!)
        case "shapeRequired": .shapeRequired(template: refusal.template!)
        case "fixedField": .fixedField(template: refusal.template!, field: refusal.field!)
        case "slotMap": .slotMap(template: refusal.template!, slot: refusal.slot!)
        case "projectionMissing": .projectionMissing(template: refusal.template!)
        case "projectionField": .projectionField(template: refusal.template!, field: refusal.field!)
        case "projectionPredicate": .projectionPredicate(template: refusal.template!, predicate: refusal.predicate!)
        case "projectionGuarantee": .projectionGuarantee(template: refusal.template!)
        default: .invalidLibrary(refusal.case)
        }
    }

    @Test func everyCaseProjectsToTheExpectedTriple() throws {
        let vector = try Self.vector()
        let library = try Self.library(vector)
        #expect(library.templates.count == 40)
        // Every template but `pattern` has gold cases (see the suite comment).
        #expect(Set(vector.cases.map(\.template)) == Set(library.templates.keys).subtracting(["pattern"]))
        for item in vector.cases {
            let p = FactTemplateProjection.project(Self.payload(item, library: library), library: library)
            #expect(Vector.Triple(subject: p.subject, predicate: p.predicate, object: p.object) == item.expected, "\(item.name)")
        }
    }

    @Test func everyCaseYieldsACanonicalValueOfThePredicatesShape() throws {
        let vector = try Self.vector()
        let library = try Self.library(vector)
        for item in vector.cases {
            let value = try #require(FactTemplateProjection.canonical(payload: Self.payload(item, library: library), library: library), "\(item.name)")
            #expect(value.predicateID == item.expected.predicate, "\(item.name)")
            #expect(value.normalizedValue == item.expected.object, "\(item.name)")
            #expect(value.shapeID == FactShapeCatalog.shape(forPredicate: item.expected.predicate)?.id, "\(item.name)")
        }
    }

    @Test func libraryValidationMatchesVector() throws {
        let vector = try Self.vector()
        let objects = try Self.templateObjects(vector)
        let raw = try #require(try JSONSerialization.jsonObject(with: Data(contentsOf:
            Self.conformance.appendingPathComponent("template_projection_v2.json"))) as? [String: Any])
        let edits = Dictionary(uniqueKeysWithValues: try #require(raw["library_cases"] as? [[String: Any]]).map {
            ($0["name"] as! String, $0["edit"] as! [String: [String: Any]]) })
        for item in vector.library_cases {
            let definitions = try Self.edited(objects, edits[item.name]!).values.map {
                try JSONDecoder().decode(FactTemplateDefinition.self, from: JSONSerialization.data(withJSONObject: $0))
            }
            guard let refusal = item.error else {
                _ = try FactTemplateLibrary(definitions: definitions, digest: "vector")
                continue
            }
            #expect(throws: Self.expected(refusal), "\(item.name)") { try FactTemplateLibrary(definitions: definitions, digest: "vector") }
        }
    }

    /// The directory loader reads each file's schema version before decoding
    /// it, so a library written for schema 1 is refused by name, not as
    /// undecodable, and one directory holding two schemas is refused as mixed.
    @Test func directoryLoaderRefusesAnotherSchemaByName() throws {
        let vector = try Self.vector()
        let objects = try Self.templateObjects(vector)
        let v3Style: [String: Any] = ["schema_version": 1, "template": "age", "parent": "Demographics", "bit": 0,
            "fields": ["subject", "age"], "field_types": ["subject": "string", "age": "string"],
            "required_fields": ["subject", "age"], "variants": [String: Any](),
            "projection": ["subject": ["subject"], "predicates": [["predicate": "other_fact", "object": "age"]]]]
        let cases: [([String: [String: Any]], FactTemplateLibraryError)] = [
            (["age.json": v3Style], .unsupportedSchemaVersion(template: "age", version: 1)),
            (["age.json": v3Style, "issue.json": objects["issue"]!], .mixedSchemaVersions(versions: [1, 2])),
            // A negative version is refused by name too, as in the Rust port.
            (["age.json": v3Style.merging(["schema_version": -1]) { $1 }], .unsupportedSchemaVersion(template: "age", version: -1))]
        for (files, expected) in cases {
            let directory = FileManager.default.temporaryDirectory.appendingPathComponent("template-schema-\(UUID().uuidString)")
            try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
            defer { try? FileManager.default.removeItem(at: directory) }
            for (name, object) in files {
                try JSONSerialization.data(withJSONObject: object).write(to: directory.appendingPathComponent(name))
            }
            #expect(throws: expected) { try FactTemplateLibrary(directory: directory, digest: "d") }
        }
    }

    /// Every template is a factoid or a fact: 20 and 20, metric and
    /// configuration factoids, routine and pattern facts, purchase's action fixed to "bought".
    @Test func libraryIsTwentyFactoidsAndTwentyFacts() throws {
        let library = try Self.library(try Self.vector())
        let shapes = library.templates.values.map(\.shape)
        #expect(shapes.filter { $0 == .factoid }.count == 20 && shapes.filter { $0 == .fact }.count == 20)
        #expect(library.templates["metric"]?.shape == .factoid && library.templates["configuration"]?.shape == .factoid)
        #expect(library.templates["routine"]?.shape == .fact && library.templates["pattern"]?.shape == .fact)
        #expect(library.templates["purchase"]?.fixed == ["action": "bought"])
        #expect(library.templates["purchase"]?.extras == ["price", "seller", "recipient"])
    }

    @Test func withoutVariantsKeepsTheProjection() throws {
        let library = try Self.library(try Self.vector())
        #expect(try library.withoutVariants().templates.mapValues(\.projection) == library.templates.mapValues(\.projection))
    }

    /// A payload from another library still projects against the one given (the
    /// re-projection reads the installed library), but the storage guard refuses it.
    @Test func storageGuardRequiresThePayloadsLibrary() throws {
        let vector = try Self.vector()
        let library = try Self.library(vector)
        let item = try #require(vector.cases.first { $0.template == "issue" })
        let own = Self.payload(item, library: library)
        let foreign = FactTemplatePayload(template: own.template, variant: nil, parent: own.parent, fields: own.fields,
            conversationDate: nil, speaker: nil, sourceRowID: "vector", libraryDigest: "another-library", bit: own.bit)
        let source = own.fields.values.joined(separator: " ")
        for (payload, admitted) in [(own, true), (foreign, false)] {
            let p = FactTemplateProjection.project(payload, library: library)
            #expect(p.subject == item.expected.subject)
            let value = try #require(FactTemplateProjection.canonical(payload: payload, library: library))
            let candidate = FactCandidate(subject: p.subject, predicate: p.predicate, object: p.object,
                evidenceQuote: source, confidence: 0.5, assertionKind: .asserted)
            #expect(FactTemplateProjection.validate(candidate: candidate, value: value, source: source, library: library) == admitted)
        }
    }

    /// A template missing from the library projects to nothing and has no canonical value.
    @Test func unknownTemplateProjectsToNothing() throws {
        let library = try Self.library(try Self.vector())
        let payload = FactTemplatePayload(template: "retired", variant: nil, parent: "P", fields: ["subject": "a", "value": "b"],
            conversationDate: nil, speaker: nil, sourceRowID: "r", libraryDigest: library.digest)
        let p = FactTemplateProjection.project(payload, library: library)
        #expect(p.subject.isEmpty && p.predicate.isEmpty && p.object.isEmpty)
        #expect(FactTemplateProjection.canonical(payload: payload, library: library) == nil)
    }
}
