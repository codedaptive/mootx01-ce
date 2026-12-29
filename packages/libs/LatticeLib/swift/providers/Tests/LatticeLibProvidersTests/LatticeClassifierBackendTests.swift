import Foundation
import ModelRuntimeKit
import Testing
@testable import LatticeLibProviders

/// Classifier vectors shared with the `lattice-lib-providers` crate.
@Suite struct LatticeClassifierBackendTests {
    @Test("reserved markers are refused in text or labels", arguments: LatticeProvidersTestSupport.selector.runtime_markers.cases)
    func runtimeMarkers(_ c: LatticeProvidersTestSupport.SelectorVector.Marker.Case) async throws {
        try await runOffPool {
            let backend = LatticeClassifierBackend(encoder: try LatticeProvidersTestSupport.encoder(), shape: .pinned, scorer: StubScorer(logits: []))
            let request = LatticeProvidersTestSupport.request(labels: c.labels, text: c.text)
            if c.reject {
                await #expect(throws: RuntimeFailure.reservedMarker) { try await backend.classify(request) }
            } else {
                let result = try await backend.classify(request)
                #expect(result.scores.count == c.labels.count)
            }
        }
    }

    @Test("maximum window probability and scorer windows match the reference", arguments: LatticeProvidersTestSupport.selector.scoring.cases)
    func fdcPoolsMaximumProbabilityAcrossWindows(_ s: LatticeProvidersTestSupport.SelectorVector.Scoring.Case) async throws {
        try await runOffPool {
            let prompts = LatticeProvidersTestSupport.prompts
            let prompt = try #require(prompts.cases.first { $0.name == s.prompt_case })
            let expected = prompts.windows.cases.first { $0.case == s.prompt_case && $0.limit == s.limit }?.windows
            let scorer = StubScorer(logits: s.window_logits)
            let backend = LatticeClassifierBackend(encoder: try LatticeProvidersTestSupport.encoder(),
                shape: .init(labelCapacity: s.label_capacity, sequenceLength: s.limit, temperature: s.temperature, classTokenPooling: .average), scorer: scorer)
            let result = try await backend.classify(LatticeProvidersTestSupport.request(labels: prompt.labels, text: prompt.text))
            let seen = await scorer.windows
            #expect(seen.map(\.ids) == (expected ?? [prompt.ids]))
            #expect(seen.count == s.window_logits.count)
            #expect(result.scores.count == s.probabilities.count)
            for (score, probability) in zip(result.scores, s.probabilities) {
                #expect(abs(score.value - probability) < 1e-12, "\(s.name) \(score.labelID)")
            }
        }
    }

    @Test("pinned classifier shape, pooling and request limits")
    func pinnedShape() async throws {
        try await runOffPool {
            let shape = LatticeClassifierShape.pinned
            #expect(shape == .init(labelCapacity: 14, sequenceLength: 1024, temperature: 1, classTokenPooling: .average))
            let label = LatticePromptEncoder.labelTokenID, text = LatticePromptEncoder.textTokenID
            let window = try LatticePrompt.window([1, label, 7, label, 8, text, 9], labelCount: 2)
            #expect(window.labelSpans == [1..<3, 3..<7])
            let pool = try LatticeWindowInputs(window: window, shape: shape).pool
            #expect(pool.count == 14_336)
            #expect(pool.indices.filter { pool[$0] != 0 } == [1, 2, 1027, 1028, 1029, 1030])
            #expect(Array(pool[0..<7]) == [0, 0.5, 0.5, 0, 0, 0, 0])
            #expect(Array(pool[1024..<1031]) == [0, 0, 0, 0.25, 0.25, 0.25, 0.25])
            let backend = LatticeClassifierBackend(encoder: try LatticeProvidersTestSupport.encoder(), shape: .pinned, scorer: StubScorer(logits: []))
            await #expect(throws: RuntimeFailure.resourceDenied) {
                try await backend.classify(LatticeProvidersTestSupport.request(labels: (0..<15).map { "label \($0)" }, text: "x"))
            }
            await #expect(throws: RuntimeFailure.resourceDenied) {
                try await backend.classify(LatticeProvidersTestSupport.request(labels: ["a"], text: String(repeating: "a", count: 131_073)))
            }
        }
    }
}
