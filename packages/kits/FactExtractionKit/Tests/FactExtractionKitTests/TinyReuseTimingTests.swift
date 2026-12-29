import Foundation
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders

#if os(macOS) && canImport(CoreAI)
/// Interleaved timing of the Core AI Tiny engine: a full prefill per prompt against reuse through `extend_b`, prompt
/// by prompt in one warm process, so the GPU load of other jobs lands on both paths alike. Every model call is timed
/// through `TimedSteps`, which forwards to the engine, so the decoder and the engine run exactly as in product.
/// Runs only when `MOOTX01_TINY_TIMING` is set beside `MOOTX01_TINY_COREAI_ASSET` (an `.aimodel` with `extend_b` and
/// `export-receipt.json`) and `MOOTX01_TINY_TOKENIZER`. A measurement, not a gate: it asserts only equal outputs.
@Suite struct TinyReuseTimingTests {
    /// The engine's model functions with every call timed, in milliseconds, and labelled by what it fed.
    final class TimedSteps: TinyKeyValueSteps {
        enum Kind: String { case prefill, extend, promptStep, outputStep }
        let engine: CoreAINuExtractEngine
        /// The prompt being fed: a step below its length feeds the prompt, at or past it an output token.
        var promptLength = 0
        private(set) var calls: [(kind: Kind, milliseconds: Double)] = []
        init(_ engine: CoreAINuExtractEngine) { self.engine = engine }
        var capacity: Int { engine.capacity }
        var extendLength: Int? { engine.extendLength }
        private func timed(_ kind: Kind, _ body: () async throws -> Int32) async rethrows -> Int32 {
            let clock = ContinuousClock(), start = clock.now
            let next = try await body()
            let elapsed = (clock.now - start).components
            calls.append((kind, Double(elapsed.seconds) * 1000 + Double(elapsed.attoseconds) / 1e15))
            return next
        }
        func prefill(_ tokens: [Int32]) async throws -> Int32 { try await timed(.prefill) { try await engine.prefill(tokens) } }
        func step(_ token: Int32, at position: Int) async throws -> Int32 {
            try await timed(position < promptLength ? .promptStep : .outputStep) { try await engine.step(token, at: position) }
        }
        func extend(_ tokens: [Int32], at start: Int) async throws -> Int32 {
            try await timed(.extend) { try await engine.extend(tokens, at: start) }
        }
        func reset() { calls = [] }
    }

    struct Call: CustomStringConvertible {
        let output: String, total: Double, feed: Double, firstOutputStep: Double, outputSteps: [Double]
        var description: String {
            let sorted = outputSteps.sorted()
            return String(format: "total %.0f ms, feed %.0f ms, first output step %.1f ms, %d output steps median %.1f ms",
                          total, feed, firstOutputStep, outputSteps.count, sorted.isEmpty ? 0 : sorted[sorted.count / 2])
        }
    }

    @Test("Interleaved full prefill and extend_b reuse: per-prompt times and their median ratio",
          .enabled(if: ProcessInfo.processInfo.environment["MOOTX01_TINY_TIMING"] != nil
                       && ProcessInfo.processInfo.environment["MOOTX01_TINY_COREAI_ASSET"] != nil
                       && ProcessInfo.processInfo.environment["MOOTX01_TINY_TOKENIZER"] != nil))
    func interleavedFullPrefillAndExtendReuse() async throws {
        let environment = ProcessInfo.processInfo.environment
        let asset = URL(fileURLWithPath: environment["MOOTX01_TINY_COREAI_ASSET"]!)
        let tokenizerURL = URL(fileURLWithPath: environment["MOOTX01_TINY_TOKENIZER"]!)
        let library = try FactTemplateLibrary(directory: TemplateProjectionConformanceTests.conformance
            .appendingPathComponent("template_projection_v2_templates"), digest: "reuse")
        let spans = ["Maya Lopez is 34 and works as a nurse at Acme General in Lisbon. She bought a blue bicycle for $300 "
                     + "last Tuesday, and her brother Leo moved to Porto in 2019.",
                     try TinyPromptV2ConformanceTests.vector().spans.first { $0.name == "long" }!.text]
        let templates = ["age", "occupation", "purchase", "residence", "relationship"]
        let prompts = try spans.flatMap { span in
            try templates.map { try SelectedTinyFactExtractor.render(library: library, selection: .init(template: $0), text: span) }
        }
        let codec = try NuExtractQwenTokenizer(tokenizerJSON: tokenizerURL)
        let stopIDs = Set(["<|endoftext|>", "<|end|>", "<|im_end|>"].compactMap { codec.specialID($0) })
        let shape = try NuExtractExportReceipt(beside: asset).prefillTokens
        func engine(_ reusesPrefix: Bool) async throws -> (TimedSteps, TinyGreedyDecoder) {
            let engine = try await CoreAINuExtractEngine(assetURL: asset, tokenizerURL: tokenizerURL, maximumNewTokens: 512,
                prefillTokens: shape, reusesPrefix: reusesPrefix)
            return (TimedSteps(engine), TinyGreedyDecoder(reusesPrefix: reusesPrefix))
        }
        let full = try await engine(false), extended = try await engine(true)
        #expect(extended.0.extendLength != nil)
        // As `CoreAINuExtractEngine.generate`, through the timed steps.
        func call(_ path: (TimedSteps, TinyGreedyDecoder), _ prompt: String) async throws -> Call {
            let tokens = codec.encode(prompt)
            path.0.reset(); path.0.promptLength = tokens.count
            let clock = ContinuousClock(), start = clock.now
            let output: String
            do {
                output = try await path.1.generate(prompt: tokens, steps: path.0, maximumNewTokens: 512, stopIDs: stopIDs,
                    beforeEachToken: {}, complete: { NuExtractFactCodec.firstJSONObject(in: codec.decode($0)) })
            } catch { output = "error: \(error)" }
            let elapsed = (clock.now - start).components
            let calls = path.0.calls
            let outputSteps = calls.filter { $0.kind == .outputStep }.map(\.milliseconds)
            return Call(output: output, total: Double(elapsed.seconds) * 1000 + Double(elapsed.attoseconds) / 1e15,
                        feed: calls.filter { $0.kind != .outputStep }.map(\.milliseconds).reduce(0, +),
                        firstOutputStep: outputSteps.first ?? 0, outputSteps: outputSteps)
        }
        // One warm-up round, then the measured rounds; the order within a pair alternates by round.
        let rounds = Int(environment["MOOTX01_TINY_TIMING_ROUNDS"] ?? "") ?? 3
        var ratios: [Double] = [], reusedRatios: [Double] = [], feedRatios: [Double] = [], stepRatios: [Double] = []
        for round in 0...rounds {
            for (index, prompt) in prompts.enumerated() {
                let fullFirst = round % 2 == 0
                let a = try await call(fullFirst ? full : extended, prompt)
                let b = try await call(fullFirst ? extended : full, prompt)
                let (f, e) = fullFirst ? (a, b) : (b, a)
                #expect(e.output == f.output)
                guard round > 0 else { continue }
                let reused = extended.1.lastReused
                print("tiny timing round \(round) prompt \(index) reused \(reused): full [\(f)] | extend_b [\(e)]")
                ratios.append(e.total / f.total)
                if reused > 0 {
                    reusedRatios.append(e.total / f.total)
                    feedRatios.append(e.feed / f.feed)
                    let fs = f.outputSteps.sorted(), es = e.outputSteps.sorted()
                    if !fs.isEmpty, !es.isEmpty { stepRatios.append(es[es.count / 2] / fs[fs.count / 2]) }
                }
            }
        }
        func median(_ values: [Double]) -> Double { let s = values.sorted(); return s.isEmpty ? .nan : s[s.count / 2] }
        print(String(format: "tiny timing medians over %d pairs: extend_b/full whole generation %.3f; %d reused pairs: whole %.3f, feed %.3f, output step %.3f",
                     ratios.count, median(ratios), reusedRatios.count, median(reusedRatios), median(feedRatios), median(stepRatios)))
    }
}
#endif
