import Foundation
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders
import FactExtractionKitTestSupport
import ModelRuntimeKit

/// Shared GLiClass runtime vectors, run by both ports (Rust:
/// `rust-providers/tests/gliclass_selector_conformance_tests.rs`): prompt ids,
/// windows, reserved markers, the finders' `<<` rewrite and scoring. The
/// runtime is exercised with a stub window scorer returning fixed logits; no
/// model loads. The finder package rules are in `FactFinderPackageConformanceTests`.
@Suite struct GliclassSelectorConformanceTests {
    static let conformance = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
        .appendingPathComponent("Conformance")

    struct PromptVector: Decodable {
        struct Case: Decodable { let name: String; let labels: [String]; let text: String; let ids: [Int32]; let special_tokens_mask: [Int] }
        struct WindowCase: Decodable { let `case`: String; let limit: Int; let windows: [[Int32]]?; let label_spans: [[[Int]]]?; let error: String? }
        struct Windows: Decodable { let cases: [WindowCase] }
        let tokenizer: String
        let label_names: [String]
        let cases: [Case]
        let windows: Windows
    }
    struct SelectorVector: Decodable {
        struct Rewrite: Decodable { struct Case: Decodable { let input: String; let output: String }; let cases: [Case] }
        struct Marker: Decodable { struct Case: Decodable { let text: String; let labels: [String]; let reject: Bool }; let cases: [Case] }
        struct Scoring: Decodable {
            struct Case: Decodable {
                let name: String; let prompt_case: String; let limit: Int; let label_capacity: Int
                let temperature: Double; let window_logits: [[Float]]; let probabilities: [Double]
            }
            let cases: [Case]
        }
        let rewrite: Rewrite
        let runtime_markers: Marker
        let scoring: Scoring
    }
    static func promptVector() throws -> PromptVector {
        try JSONDecoder().decode(PromptVector.self, from: Data(contentsOf: conformance.appendingPathComponent("gliclass_prompt_ids_v1.json")))
    }
    static func selectorVector() throws -> SelectorVector {
        try JSONDecoder().decode(SelectorVector.self, from: Data(contentsOf: conformance.appendingPathComponent("gliclass_selector_v1.json")))
    }
    private static let sharedEncoder = Result {
        try GliclassPromptEncoder(tokenizerURL: conformance.appendingPathComponent("gliclass_tokenizer_v1.json"))
    }
    static func encoder() throws -> GliclassPromptEncoder {
        try sharedEncoder.get()
    }

    @Test("prompt ids equal the HF tokenizer.json reference, [CLS]/[SEP] included")
    func promptIDs() async throws {
        try await offPool {
            let vector = try Self.promptVector(), encoder = try Self.encoder()
            #expect(vector.tokenizer == "gliclass_tokenizer_v1.json")
            #expect(vector.cases.count >= 10)
            for c in vector.cases {
                #expect(encoder.ids(labels: c.labels, text: c.text) == c.ids, "\(c.name)")
                #expect(c.special_tokens_mask == [1] + Array(repeating: 0, count: c.ids.count - 2) + [1], "\(c.name)")
            }
        }
    }

    @Test("windows keep labels and specials in every window, as Rust classification_windows_for")
    func windows() throws {
        let vector = try Self.promptVector(), tokens = try Self.encoder().tokens
        let cases = Dictionary(uniqueKeysWithValues: vector.cases.map { ($0.name, $0) })
        for w in vector.windows.cases {
            let ids = cases[w.case]!.ids
            let mask = [true] + Array(repeating: false, count: ids.count - 2) + [true]
            if let error = w.error {
                #expect(error == "requestLimitExceeded")
                #expect(throws: RuntimeFailure.requestLimitExceeded, "\(w.case)@\(w.limit)") {
                    try GliclassPrompt.windows(ids: ids, specialMask: mask, limit: w.limit, separator: tokens.separator)
                }
                continue
            }
            let windows = try GliclassPrompt.windows(ids: ids, specialMask: mask, limit: w.limit, separator: tokens.separator)
            #expect(windows == w.windows!, "\(w.case)@\(w.limit)")
            for (window, spans) in zip(windows, w.label_spans!) {
                let labelCount = cases[w.case]!.labels.count
                let pooled = try GliclassPrompt.window(window, labelCount: labelCount, tokens: tokens, textFeatures: false)
                #expect(pooled.labelSpans.map { [$0.lowerBound, $0.upperBound] } == spans, "\(w.case)@\(w.limit)")
            }
        }
    }

    @Test("the runtime refuses exactly the four reserved markers, in text or labels")
    func runtimeMarkers() async throws {
        try await offPool {
            let vector = try Self.selectorVector(), encoder = try Self.encoder()
            for c in vector.runtime_markers.cases {
                let backend = GliclassRuntimeBackend(encoder: encoder, shape: GliclassSelectorFixture.fourteenLabels, textFeatures: false, scorer: StubScorer(logits: []))
                let request = GliclassSelectorFixture.request(labels: c.labels, text: c.text)
                if c.reject {
                    await #expect(throws: RuntimeFailure.reservedMarker, "\(c.text)") { try await backend.classify(request) }
                } else {
                    let result = try await backend.classify(request)
                    #expect(result.scores.count == c.labels.count, "\(c.text)")
                }
            }
        }
    }

    @Test("the finders rewrite << to '< <' left to right, as Python str.replace")
    func rewrite() throws {
        for c in try Self.selectorVector().rewrite.cases {
            #expect(RuntimeFactFinders.rewrite(c.input) == c.output, "\(c.input.debugDescription)")
        }
    }

    @Test("probability is sigmoid(max window logit / temperature); windows reach the scorer unchanged")
    func scoring() async throws {
        try await offPool {
            let prompts = try Self.promptVector(), vector = try Self.selectorVector(), encoder = try Self.encoder()
            let cases = Dictionary(uniqueKeysWithValues: prompts.cases.map { ($0.name, $0) })
            for s in vector.scoring.cases {
                let prompt = cases[s.prompt_case]!
                let expected = prompts.windows.cases.first { $0.case == s.prompt_case && $0.limit == s.limit }?.windows
                let scorer = StubScorer(logits: s.window_logits)
                let backend = GliclassRuntimeBackend(encoder: encoder,
                    shape: .init(labelCapacity: s.label_capacity, sequenceLength: s.limit, temperature: s.temperature, classTokenPooling: .average), textFeatures: false, scorer: scorer)
                let result = try await backend.classify(GliclassSelectorFixture.request(labels: prompt.labels, text: prompt.text))
                let seen = await scorer.windows
                #expect(seen.map(\.ids) == (expected ?? [prompt.ids]), "\(s.name)")
                #expect(seen.count == s.window_logits.count, "\(s.name)")
                #expect(result.scores.count == s.probabilities.count, "\(s.name)")
                for (score, probability) in zip(result.scores, s.probabilities) {
                    #expect(abs(score.value - probability) < 1e-12, "\(s.name) \(score.labelID)")
                }
            }
        }
    }

    @Test("the runtime refuses requests past its limits and no labels", arguments: [
        ("shape capacity", (0..<15).map { "label \($0)" }, "x", 15, RuntimeFailure.requestLimitExceeded),
        ("request limit", ["a", "b"], "x", 1, RuntimeFailure.requestLimitExceeded),
        ("text bytes", ["a"], String(repeating: "a", count: 131_073), 1, RuntimeFailure.requestLimitExceeded),
        ("no labels", [], "x", 1, RuntimeFailure.resourceDenied),
    ])
    func limits(name: String, labels: [String], text: String, limit: Int, expected: RuntimeFailure) async throws {
        try await offPool {
            let scorer = StubScorer(logits: [])
            let backend = GliclassRuntimeBackend(encoder: try Self.encoder(), shape: GliclassSelectorFixture.fourteenLabels, textFeatures: false, scorer: scorer)
            let request = ClassificationRequest(requestID: UUID(), text: text,
                labels: labels.enumerated().map { RuntimeLabel(id: "l\($0.offset)", text: $0.element) },
                multiLabel: true, taskRecipe: "test", limit: limit, deadline: .distantFuture)
            await #expect(throws: expected, "\(name)") { try await backend.classify(request) }
            #expect(await scorer.windows.isEmpty, "\(name)")
        }
    }

    /// Lists `birthday` only, with no variant, as the finders list it.
    struct BirthdaySelector: FactSpanListSelector {
        func split(text: String, maximumContentTokens: Int) async throws -> [FactTemplateSourceSpan] {
            [.init(text: text, startScalar: 0, endScalar: text.unicodeScalars.count)]
        }
        func find(text: String) async throws -> [FactTemplateFinding] { [.init(template: "birthday", confidence: 0.99)] }
    }

    @Test("a birthday selected without a variant is kept when its date has any birthday precision")
    func variantlessBirthdayFactsSurviveTheParser() async throws {
        // The flattened v4 birthday, occupation and residence templates.
        let library = try FactTemplateLibrary(definitions: ["birthday", "occupation", "residence"].map { name in
            try JSONDecoder().decode(FactTemplateDefinition.self, from: Data(contentsOf: TemplateProjectionConformanceTests.conformance
                .appendingPathComponent("template_projection_v2_templates/\(name).json")))
        }, digest: "birthday-precision")
        func facts(_ date: String) async throws -> ShapedFactResult {
            let extractor = SelectedTinyFactExtractor(spec: .init(providerID: "test", modelID: "tiny", modelVersion: "1",
                schemaVersion: "1", extractorKind: .specializedModel, maximumInputCharacters: 10_000, maximumFactsPerSource: 8),
                library: library, selector: BirthdaySelector()) { _, _ in
                    #"{"birthday":[{"Subject":"Laura","Value":"\#(date)","Qualifier":""}]}"#
                }
            let text = "Laura's birthday is \(date)."
            return try await extractor.extractShaped(.init(request: .init(sourceID: "s", sourceDigest: "d", sourceText: text,
                eligibleSourceSpans: [.init(start: 0, end: text.unicodeScalars.count, startUTF8Byte: 0, endUTF8Byte: text.utf8.count)],
                maximumFacts: 8), sourceRevision: .init(estateID: "e", sourceID: "s", contentDigest: "d", contextRevision: ""),
                shapeIDs: [], workBudget: .init(maximumInputTokens: 6144, maximumChunks: 8, maximumFacts: 8)))
        }
        for date in ["June 14", "June", "next week", "June 14, 1990"] {
            let result = try await facts(date)
            #expect(result.canonicalCandidates.count == 1, "\(date): \(result.rejectedReasons)")
            #expect(result.canonicalCandidates.first?.canonicalValue.templatePayload?.variant == nil)
        }
        #expect(try await facts("soon").rejectedReasons == ["birthday:invalid_birthday_precision"])
    }
}
