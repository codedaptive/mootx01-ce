import Foundation
import Testing
import FactExtractionKit

/// The shared `template_integer_fields_v1.json` vector pins how a template's
/// integer fields decode: an integral number written as `2.0` or `4e0` is an
/// integer, a non-integral one or one outside the integer range refuses the
/// library. The Rust port reads the same file
/// (`rust/tests/template_integer_fields_conformance.rs`).
@Suite struct TemplateIntegerFieldsConformanceTests {
    @Test func integerFieldsDecodeAsTheVectorSays() throws {
        let url = TemplateProjectionConformanceTests.conformance.appendingPathComponent("template_integer_fields_v1.json")
        let vector = try #require(try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [String: Any])
        let base = try #require(vector["template"] as? String)
        let cases = try #require(vector["cases"] as? [[String: Any]])
        #expect(cases.count == 8)
        for item in cases {
            let name = try #require(item["name"] as? String)
            var text = base
            for pair in try #require(item["replace"] as? [[String]]) {
                #expect(text.contains(pair[0]), "\(name)")
                text = text.replacingOccurrences(of: pair[0], with: pair[1])
            }
            let directory = FileManager.default.temporaryDirectory.appendingPathComponent("integer-fields-\(UUID().uuidString)")
            try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
            defer { try? FileManager.default.removeItem(at: directory) }
            try Data(text.utf8).write(to: directory.appendingPathComponent("age.json"))
            let result = Result { try FactTemplateLibrary(directory: directory, digest: "integer-fields") }
            if let expected = item["expected"] as? [String: Int] {
                let definition = try #require(try result.get().templates["age"], "\(name)")
                #expect(definition.schemaVersion == expected["schema_version"], "\(name)")
                #expect(definition.bit == expected["bit"], "\(name)")
            } else {
                let error = try #require(item["error"] as? [String: Any])
                switch (error["case"] as? String, result) {
                case ("invalidLibrary", .failure(FactTemplateLibraryError.invalidLibrary)): break
                case ("unsupportedSchemaVersion", .failure(FactTemplateLibraryError.unsupportedSchemaVersion(let template, let version))):
                    #expect(template == error["template"] as? String && version == error["version"] as? Int, "\(name)")
                default: Issue.record("\(name): expected \(error), got \(result)")
                }
            }
        }
    }
}
