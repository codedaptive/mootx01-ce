#if os(macOS) && canImport(CoreAI)
@testable import FactExtractionKitProviders
import FactExtractionKit
import Foundation
import ModelRuntimeKit
import Testing

enum TinyLiveFixtures {
    static let conformance = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().appendingPathComponent("Conformance")
    static let templates = ["age", "occupation", "purchase", "residence", "relationship"]

    struct PromptVector: Decodable {
        struct Span: Decodable { let name: String, text: String }
        let spans: [Span]
    }

    static func longSpan() throws -> String {
        let vector = try JSONDecoder().decode(
            PromptVector.self, from: Data(contentsOf: conformance.appendingPathComponent("tiny_prompt_v2.json")))
        return try #require(vector.spans.first { $0.name == "long" }).text
    }

    static func spans() throws -> [String] {
        ["Maya Lopez is 34 and works as a nurse at Acme General in Lisbon. She bought a blue bicycle for $300 "
         + "last Tuesday, and her brother Leo moved to Porto in 2019.", try longSpan()]
    }

    static func prompts() throws -> [String] {
        let library = try FactTemplateLibrary(
            directory: conformance.appendingPathComponent("template_projection_v2_templates"), digest: "reuse")
        return try spans().flatMap { span in
            try templates.map { try SelectedTinyFactExtractor.render(library: library, selection: .init(template: $0), text: span) }
        }
    }

    struct LiveRun {
        let placement: ModelPlacement?
        let texts: [String]
        let reused: [Int]
        let extendChunks: [Int]
        let errors: [Int: String]
    }

    static func liveRun(_ label: String, asset: URL, tokenizer: URL, prompts: [String]) async throws -> LiveRun {
        let prefillTokens = try NuExtractExportReceipt(beside: asset).prefillTokens
        let record = ModelPlacements()
        let engine = try await CoreAINuExtractEngine(assetURL: asset, tokenizerURL: tokenizer, maximumNewTokens: 512,
                                                     prefillTokens: prefillTokens, reusesPrefix: true,
                                                     extendsThroughExtendB: true, preferredUnit: .neuralEngine,
                                                     placements: record)
        let placement = record.all().first { $0.model == "tiny" }
        print("tiny q8 live \(label) placement: unit \(placement?.unit.rawValue ?? "none"), requested "
              + "\(placement?.requestedUnit.rawValue ?? "none"), fallback \(placement?.fallbackReason ?? "none")")
        print("tiny q8 live \(label) extendLength: \(engine.extendLength.map(String.init) ?? "none")")
        var texts: [String] = [], reused: [Int] = [], extendChunks: [Int] = [], errors: [Int: String] = [:]
        for (index, prompt) in prompts.enumerated() {
            do {
                texts.append(try await engine.generate(prompt))
                reused.append(engine.lastReusedTokens)
            } catch {
                texts.append("")
                reused.append(0)
                errors[index] = "\(error)"
            }
            extendChunks.append(engine.lastExtendChunks)
            print("tiny q8 live \(label) prompt \(index) reused \(reused[index]): \(errors[index].map { "error: " + $0 } ?? texts[index])")
        }
        return LiveRun(placement: placement, texts: texts, reused: reused, extendChunks: extendChunks, errors: errors)
    }
}
#endif
