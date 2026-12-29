import Foundation
import ModelRuntimeKit
import Testing
@testable import LatticeLibProviders

/// Prompt vectors shared with the `lattice-lib-providers` crate.
@Suite struct LatticePromptTests {
    @Test("prompt ids match the tokenizer reference", arguments: LatticeProvidersTestSupport.prompts.cases)
    func promptIDs(_ c: LatticeProvidersTestSupport.PromptVector.Case) async throws {
        try await runOffPool {
            let vector = LatticeProvidersTestSupport.prompts, encoder = try LatticeProvidersTestSupport.encoder()
            #expect(vector.tokenizer == "gliclass_tokenizer_v1.json")
            #expect(vector.cases.count >= 10)
            #expect(encoder.ids(labels: c.labels, text: c.text) == c.ids)
        }
    }

    @Test("windows retain labels and specials", arguments: LatticeProvidersTestSupport.prompts.windows.cases)
    func windows(_ w: LatticeProvidersTestSupport.PromptVector.WindowCase) throws {
        let prompt = try #require(LatticeProvidersTestSupport.prompts.cases.first { $0.name == w.case })
        let mask = prompt.special_tokens_mask.map { $0 == 1 }
        if w.error != nil {
            #expect(throws: RuntimeFailure.resourceDenied) {
                try LatticePrompt.windows(ids: prompt.ids, specialMask: mask, limit: w.limit)
            }
            return
        }
        let windows = try LatticePrompt.windows(ids: prompt.ids, specialMask: mask, limit: w.limit)
        #expect(windows == (try #require(w.windows)))
        let expectedSpans = try #require(w.label_spans)
        for (window, spans) in zip(windows, expectedSpans) {
            let pooled = try LatticePrompt.window(window, labelCount: prompt.labels.count)
            #expect(pooled.labelSpans.map { [$0.lowerBound, $0.upperBound] } == spans)
        }
    }
}
