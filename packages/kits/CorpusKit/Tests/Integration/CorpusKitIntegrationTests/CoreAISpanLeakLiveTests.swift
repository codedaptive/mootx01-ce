#if os(macOS) && canImport(CoreAI)
import Foundation
import Testing
import CorpusKit
import CorpusKitTestSupport
import ModelRuntimeKit
@testable import CorpusKitProviders

@Suite("Core AI span encoder leak live check", .serialized,
       .enabled(if: ProcessInfo.processInfo.environment["MOOT_VEA_COREAI_EMBED_ASSET"] != nil ||
                    ProcessInfo.processInfo.environment["MOOT_SPAN_COREAI_ASSET"] != nil))
struct CoreAISpanLeakLiveTests {
    @Test(.timeLimit(.minutes(20)), arguments: Form.available)
    func steadyStatePlateausAfterWarmUp(form: Form) async throws {
        try await GlobalTestLock.shared.withLock {
            try await withScratch(form) { scratch, tokenizer in
                print(try ProcessCoreAICensus.take().line("\(form.rawValue).beforeLoad"))
                let inference = try await load(scratch, tokenizer)
                print(try await ProcessCoreAICensus.take().line("\(form.rawValue).loaded", extra: entrypoints(inference)))
                let tokens = tokenizer.tokenize("small blue bird")
                for shape in inference.ladder.shapes {
                    let tiled = (0..<shape.rows).map { _ in tokens }
                    switch inference.models {
                    case .oneAsset(let model):
                        let batch = CoreAISpanInference.batchInputs(tokenLists: tiled, shape: shape, padTokenID: tokenizer.padTokenID)
                        _ = try await model.run(shape: shape, inputs: [
                            CoreAISpanInference.inputIDsName: .int16(batch.ids),
                            CoreAISpanInference.attentionMaskName: .float16(batch.mask),
                        ])
                    case .twoAsset:
                        let batch = try CoreAISpanInference.hiLoBatchInputs(tokenLists: tiled, shape: shape,
                                                                           padTokenID: tokenizer.padTokenID)
                        _ = try await inference.pooled(for: batch)
                    }
                }
                let warm = try ProcessCoreAICensus.take()
                print(try await warm.line("\(form.rawValue).warm", extra: entrypoints(inference)))
                #expect(warm.mappedPayloads > 0 || warm.aneThreads > 0, "the census sees no engine program after a warm engine load")
                var generator = Generator()
                for _ in 0..<24 { _ = try await inference.pooledBatch(generator.batch()) }
                let steady = try ProcessCoreAICensus.take()
                let cached = try await entrypoints(inference)
                print(try steady.line("\(form.rawValue).steady", extra: cached))
                #expect(steady.mappedPayloads == warm.mappedPayloads)
                #expect(steady.mappedUnlinked == warm.mappedUnlinked)
                #expect(steady.openUnlinkedPayloads == warm.openUnlinkedPayloads)
                #expect(steady.aneThreads <= warm.aneThreads)
                #expect(steady.modelOpens == warm.modelOpens)
                for count in cached.values {
                    #expect(count <= inference.ladder.shapes.count)
                }
            }
        }
    }

    @Test(.timeLimit(.minutes(20)), arguments: Form.available)
    func droppedEncoderReleasesItsPrograms(form: Form) async throws {
        try await GlobalTestLock.shared.withLock {
            try await withScratch(form) { scratch, tokenizer in
                let baseline = try ProcessCoreAICensus.take()
                print(try baseline.line("\(form.rawValue).beforeReloads"))
                for attempt in 1...4 {
                    try await loadRunAndDrop(scratch, tokenizer)
                    try await Task.sleep(for: .seconds(3))
                    let after = try ProcessCoreAICensus.take()
                    print(try after.line("\(form.rawValue).dropped\(attempt)"))
                    print(try after.line("\(form.rawValue).released", extra: [
                        "attempt": attempt, "payloadDelta": after.mappedPayloads - baseline.mappedPayloads,
                        "mappedUnlinkedDelta": after.mappedUnlinked - baseline.mappedUnlinked,
                        "openUnlinkedDelta": after.openUnlinkedPayloads - baseline.openUnlinkedPayloads,
                        "threadDelta": after.aneThreads - baseline.aneThreads,
                    ]))
                    #expect(after.mappedPayloads == baseline.mappedPayloads)
                    #expect(after.mappedUnlinked == baseline.mappedUnlinked)
                    #expect(after.openUnlinkedPayloads == baseline.openUnlinkedPayloads)
                    #expect(after.aneThreads == baseline.aneThreads)
                    #expect(after.modelOpens - baseline.modelOpens == attempt * form.opensPerAttempt)
                }
            }
        }
    }

    @Test(.timeLimit(.minutes(20)), arguments: Form.available)
    func failedAndRetriedOpensLeaveNoPayload(form: Form) async throws {
        try await GlobalTestLock.shared.withLock {
            try await withScratch(form) { _, _ in
                let env = ProcessInfo.processInfo.environment
                let url: URL
                let inputs: [String]
                let output: String
                let prefix: String
                switch form {
                case .twoAsset:
                    url = URL(fileURLWithPath: try #require(env["MOOT_VEA_COREAI_EMBED_ASSET"]), isDirectory: true)
                    inputs = [CoreAISpanInference.inputHiName, CoreAISpanInference.inputLoName]
                    output = CoreAISpanInference.embeddingsName
                    prefix = CoreAITwoAssetNames.embedFunctionPrefix
                case .oneAsset:
                    url = URL(fileURLWithPath: try #require(env["MOOT_SPAN_COREAI_ASSET"]), isDirectory: true)
                    inputs = [CoreAISpanInference.inputIDsName, CoreAISpanInference.attentionMaskName]
                    output = CoreAISpanInference.pooledName
                    prefix = ""
                }
                let absent = CoreAIEntrypointAsset(url: url, functionPrefix: "absent_", inputNames: inputs, outputName: output)
                let real = CoreAIEntrypointAsset(url: url, functionPrefix: prefix, inputNames: inputs, outputName: output)
                let baseline = try ProcessCoreAICensus.take()
                print(try baseline.line("\(form.rawValue).beforeFailedOpens"))
                for attempt in 1...3 {
                    do {
                        _ = try await CoreAIEntrypointModel.open(absent, unit: .neuralEngine)
                        Issue.record("absent entrypoint prefix unexpectedly loaded")
                    } catch let error as EncoderError {
                        guard case .loadFailed = error else { throw error }
                    }
                    try await Task.sleep(for: .seconds(3))
                    let after = try ProcessCoreAICensus.take()
                    print(try after.line("\(form.rawValue).failedOpen\(attempt)"))
                    #expect(after.mappedPayloads == baseline.mappedPayloads)
                    #expect(after.mappedUnlinked == baseline.mappedUnlinked)
                    #expect(after.openUnlinkedPayloads == baseline.openUnlinkedPayloads)
                    #expect(after.aneThreads == baseline.aneThreads)
                    #expect(after.modelOpens - baseline.modelOpens == attempt)
                }
                for attempt in 1...3 {
                    var threw = 0
                    do { _ = try await CoreAIEntrypointModel.engineReattempt(real, policy: .live) }
                    catch { threw = 1 }
                    try await Task.sleep(for: .seconds(3))
                    let after = try ProcessCoreAICensus.take()
                    print(try after.line("\(form.rawValue).reattempt\(attempt)", extra: ["threw": threw]))
                    #expect(threw == 0)
                    #expect(after.mappedPayloads == baseline.mappedPayloads)
                    #expect(after.mappedUnlinked == baseline.mappedUnlinked)
                    #expect(after.openUnlinkedPayloads == baseline.openUnlinkedPayloads)
                    #expect(after.aneThreads == baseline.aneThreads)
                    #expect(after.modelOpens - baseline.modelOpens == 3 + attempt)
                }
            }
        }
    }
}
#endif
