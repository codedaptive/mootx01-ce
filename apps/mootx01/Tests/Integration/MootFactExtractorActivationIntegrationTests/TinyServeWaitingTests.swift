#if os(macOS) && canImport(CoreAI) && canImport(MootAIProgram)
import FactExtractionKit
import Foundation
import ModelRuntimeKit
import Testing
@testable import FactExtractionKitProviders
@testable import MootAIProgram

@Suite(.serialized)
struct TinyServeWaitingTests {
    @Test func heldCompileAheadClaimAnswersWaitingWithoutRecording() async throws {
        try await withTinyServeTemporaryRoot { root in
            try CoreAITinyLoadClaim.process.claim()
            defer { CoreAITinyLoadClaim.process.release() }

            let config = try CoreAINuExtractWorkerConfiguration(
                assetURL: root.appendingPathComponent("tiny.aimodel"),
                tokenizerURL: root.appendingPathComponent("tokenizer.json"), modelVersion: "v", prefillTokens: 64)
            let host = ModelHost(loaders: MootAICommand.loaders(extractor: config, spanEncoder: nil, pairScorer: nil))
            let request = MootAIProtocol.Request(protocolVersion: 6, requestID: 9,
                extraction: try MootAIPayload(encoding: FactExtractionRequest(
                    sourceID: "s", sourceDigest: "d", sourceText: "Ada", eligibleSourceSpans: [], maximumFacts: 2)))
            let (response, calls) = await observingCompileAhead { await MootAIWire.answer(request, host: host) }

            #expect(response.errorCode == "waiting")
            #expect(await host.loadStates().isEmpty)
            #expect(calls.filter { $0.0 == "nuextract" }.isEmpty)
        }
    }

    @Test func missingGPUEntryQueuesTinyCompileAhead() async throws {
        try await withTinyServeTemporaryRoot { root in
            try tinyPlaceholderFixture(in: root)
            let config = try CoreAINuExtractWorkerConfiguration(
                assetURL: root.appendingPathComponent("tiny.aimodel"),
                tokenizerURL: root.appendingPathComponent("tokenizer.json"), modelVersion: "v", prefillTokens: 64)
            let host = ModelHost(loaders: MootAICommand.loaders(extractor: config, spanEncoder: nil, pairScorer: nil))
            let request = MootAIProtocol.Request(protocolVersion: 6, requestID: 9,
                extraction: try MootAIPayload(encoding: FactExtractionRequest(
                    sourceID: "s", sourceDigest: "d", sourceText: "Ada", eligibleSourceSpans: [], maximumFacts: 2)))
            let (_, calls) = await observingCompileAhead { await MootAIWire.answer(request, host: host) }

            #expect(calls.count == 1)
            #expect(calls.first?.0 == "nuextract")
            #expect(calls.first?.1 == .gpu)
        }
    }
}
#endif
