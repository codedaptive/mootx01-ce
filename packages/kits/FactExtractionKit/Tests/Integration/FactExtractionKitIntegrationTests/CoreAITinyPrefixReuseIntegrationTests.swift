#if os(macOS) && canImport(CoreAI)
import Foundation
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders

@Suite struct CoreAITinyPrefixReuseIntegrationTests {
    @Test("The Core AI Tiny model gives identical outputs with a full prefill and with reuse through decode_b and extend_b",
          .enabled(if: ProcessInfo.processInfo.environment["MOOTX01_TINY_COREAI_ASSET"] != nil
                       && ProcessInfo.processInfo.environment["MOOTX01_TINY_TOKENIZER"] != nil))
    func coreAITinyOutputsAreIdenticalWithAndWithoutReuse() async throws {
        let environment = ProcessInfo.processInfo.environment
        let asset = URL(fileURLWithPath: environment["MOOTX01_TINY_COREAI_ASSET"]!)
        let tokenizer = URL(fileURLWithPath: environment["MOOTX01_TINY_TOKENIZER"]!)
        let library = try FactTemplateLibrary(directory: TinyLiveFixtures.conformance
            .appendingPathComponent("template_projection_v2_templates"), digest: "reuse")
        let spans = ["Maya Lopez is 34 and works as a nurse at Acme General in Lisbon. She bought a blue bicycle for $300 "
                     + "last Tuesday, and her brother Leo moved to Porto in 2019.",
                     try TinyLiveFixtures.longSpan()]
        let templates = ["age", "occupation", "purchase", "residence", "relationship"]
        let prompts = try spans.flatMap { span in
            try templates.map { try SelectedTinyFactExtractor.render(library: library, selection: .init(template: $0), text: span) }
        }
        let codec = try NuExtractQwenTokenizer(tokenizerJSON: tokenizer)
        for (index, prompt) in prompts.enumerated() {
            let prefix = codec.encode("<|input|>\n### Text:\n" + spans[index / templates.count] + "\n\n### Template:\n")
            #expect(Array(codec.encode(prompt).prefix(prefix.count)) == prefix)
        }
        func outputs(reusesPrefix: Bool, extendsThroughExtendB: Bool, maximumNewTokens: Int = 512)
            async throws -> (texts: [String], reused: [Int], cold: Duration, warm: Duration) {
            let engine = try await CoreAINuExtractEngine(assetURL: asset, tokenizerURL: tokenizer,
                maximumNewTokens: maximumNewTokens, prefillTokens: try NuExtractExportReceipt(beside: asset).prefillTokens,
                reusesPrefix: reusesPrefix, extendsThroughExtendB: extendsThroughExtendB)
            #expect((engine.extendLength != nil) == extendsThroughExtendB)
            var passes: [(texts: [String], reused: [Int], time: Duration)] = []
            for _ in 0..<2 {
                var texts: [String] = [], reused: [Int] = []
                let clock = ContinuousClock(), start = clock.now
                for prompt in prompts {
                    do { texts.append(try await engine.generate(prompt)) } catch { texts.append("error: \(error)") }
                    reused.append(engine.lastReusedTokens)
                }
                passes.append((texts, reused, clock.now - start))
            }
            #expect(passes[1].texts == passes[0].texts)
            return (passes[1].texts, passes[1].reused, passes[0].time, passes[1].time)
        }
        func perPrompt(_ duration: Duration) -> Duration { duration / prompts.count }
        let extended = try await outputs(reusesPrefix: true, extendsThroughExtendB: true)
        print("core-ai tiny reuse: extend_b path done")
        let decoded = try await outputs(reusesPrefix: true, extendsThroughExtendB: false)
        let full = try await outputs(reusesPrefix: false, extendsThroughExtendB: false)
        print("core-ai tiny reuse, \(prompts.count) prompts, generation time per prompt (warm / cold): "
              + "full prefill \(perPrompt(full.warm)) / \(perPrompt(full.cold)), "
              + "decode_b reuse \(perPrompt(decoded.warm)) / \(perPrompt(decoded.cold)), "
              + "extend_b reuse \(perPrompt(extended.warm)) / \(perPrompt(extended.cold)); "
              + "reused tokens per call \(extended.reused)")
        let feedExtend = try await outputs(reusesPrefix: true, extendsThroughExtendB: true, maximumNewTokens: 1)
        let feedDecode = try await outputs(reusesPrefix: true, extendsThroughExtendB: false, maximumNewTokens: 1)
        let feedFull = try await outputs(reusesPrefix: false, extendsThroughExtendB: false, maximumNewTokens: 1)
        print("core-ai tiny reuse, prompt-feed time per prompt (warm / cold): "
              + "full prefill \(perPrompt(feedFull.warm)) / \(perPrompt(feedFull.cold)), "
              + "decode_b reuse \(perPrompt(feedDecode.warm)) / \(perPrompt(feedDecode.cold)), "
              + "extend_b reuse \(perPrompt(feedExtend.warm)) / \(perPrompt(feedExtend.cold))")
        print("core-ai tiny reuse outputs: \(full.texts)")
        #expect(decoded.texts == full.texts)
        #expect(extended.texts == full.texts)
        #expect(full.reused.allSatisfy { $0 == 0 })
        #expect(decoded.reused == extended.reused)
        for (index, count) in extended.reused.enumerated() where index % templates.count != 0 {
            #expect(count > codec.encode(spans[index / templates.count]).count)
        }
    }
}
#endif
