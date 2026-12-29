import Foundation
import Testing
import FactExtractionKit

/// Contract 2.0.0 C1b conformance: the shared `template_v4_conversion_v1.json`
/// vector pins how `mootx01 upgrade` converts a stored payload whose fields are
/// v3 names into v4 fields (`FactTemplateDefinition.convertedFields`), equal to
/// the model lab's reference implementation in `shared/common/shapes.py` `to_v4` over gold labels, and that a payload already in
/// v4 fields is left as it is. The Rust port reads the same file
/// (`rust/tests/template_v4_conversion_conformance.rs`).
@Suite struct TemplateV4ConversionConformanceTests {
    struct Vector: Decodable {
        struct Case: Decodable {
            let name: String; let kind: String; let template: String
            let fields: [String: String]; let expected: [String: String]
        }
        let templates_directory: String
        let library_digest: String
        let cases: [Case]
    }

    static func vector() throws -> Vector {
        try JSONDecoder().decode(Vector.self, from: Data(contentsOf: TemplateProjectionConformanceTests.conformance
            .appendingPathComponent("template_v4_conversion_v1.json")))
    }

    @Test func everyCaseConvertsAsShapesToV4() throws {
        let vector = try Self.vector()
        let library = try FactTemplateLibrary(directory: TemplateProjectionConformanceTests.conformance
            .appendingPathComponent(vector.templates_directory), digest: vector.library_digest)
        #expect(Set(vector.cases.filter { $0.kind == "convert" }.map(\.template)).count == 39)
        for item in vector.cases {
            let definition = try #require(library.templates[item.template], "\(item.name)")
            let converted = definition.convertedFields(item.fields)
            switch item.kind {
            case "convert": #expect(converted == item.expected, "\(item.name)")
            default:
                #expect(converted == nil, "\(item.name)")
                #expect(item.fields == item.expected, "\(item.name)")
            }
        }
    }

    /// Conversion is not repeated: a converted payload's keys are all fields
    /// of its template, so converting it again is a no-op (nil).
    @Test func aConvertedPayloadIsNotConvertedAgain() throws {
        let vector = try Self.vector()
        let library = try FactTemplateLibrary(directory: TemplateProjectionConformanceTests.conformance
            .appendingPathComponent(vector.templates_directory), digest: vector.library_digest)
        for item in vector.cases where item.kind == "convert" {
            #expect(library.templates[item.template]!.convertedFields(item.expected) == nil, "\(item.name)")
        }
    }
}
