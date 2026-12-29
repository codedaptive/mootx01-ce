import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitProviders

/// Contract 2.0.0 C5 v2: `SelectedTinyFactExtractor.render` reproduces
/// the model lab's reference implementation in `shared/common/tiny_prompt.py` `render` byte for byte for every templates-v4
/// template on three spans (non-ASCII text, code, a long span). The vector is
/// `Tests/Conformance/tiny_prompt_v2.json`, written by `tiny_prompt_v2.py` from
/// the lab code; the Rust twin is `rust-providers/tests/tiny_prompt_v2_conformance.rs`.
@Suite struct TinyPromptV2ConformanceTests {
    struct Vector: Decodable {
        struct Span: Decodable { let name: String; let text: String; let prefix: String }
        struct Case: Decodable { let template: String; let span: String; let prompt: String }
        let templates_directory: String
        let spans: [Span]
        let cases: [Case]
    }

    static func vector() throws -> Vector {
        try JSONDecoder().decode(Vector.self, from: Data(contentsOf: TemplateProjectionConformanceTests.conformance
            .appendingPathComponent("tiny_prompt_v2.json")))
    }

    @Test("Every templates-v4 template renders the lab's text-first prompt byte for byte")
    func everyTemplateRendersTheLabPrompt() throws {
        let vector = try Self.vector()
        let library = try FactTemplateLibrary(directory: TemplateProjectionConformanceTests.conformance
            .appendingPathComponent(vector.templates_directory), digest: "tiny-prompt-v2")
        #expect(vector.cases.count == 120)
        #expect(Set(vector.cases.map(\.template)) == Set(library.templates.keys))
        let spans = Dictionary(uniqueKeysWithValues: vector.spans.map { ($0.name, $0) })
        for item in vector.cases {
            let span = try #require(spans[item.span])
            let prompt = try SelectedTinyFactExtractor.render(library: library, selection: .init(template: item.template), text: span.text)
            #expect(prompt == item.prompt, "\(item.template) on \(item.span)")
            // Every entry on a span shares the span-only prefix a runtime can keep.
            #expect(prompt.hasPrefix(span.prefix), "\(item.template) on \(item.span)")
        }
    }
}
