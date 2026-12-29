// codechi:test zit
#if os(macOS) && canImport(CoreAI)
import Foundation
import Testing
import CorpusKit
import CorpusKitTestSupport
@testable import CorpusKitProviders

extension CEMCoreAILiveTests {
    @Test("a dead Core AI pair asset propagates its reason", arguments: [true, false])
    func pairDeadReason(embedDies: Bool) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let env = ProcessInfo.processInfo.environment
            let embed = URL(fileURLWithPath: try #require(env["MOOT_CEM_COREAI_EMBED_ASSET"]), isDirectory: true)
            let encode = URL(fileURLWithPath: try #require(env["MOOT_CEM_COREAI_ENCODE_ASSET"]), isDirectory: true)
            let vocabSource = URL(fileURLWithPath: try #require(env["MOOT_CEM_VOCAB"]))
            let scratch = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
            try FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
            defer { try? FileManager.default.removeItem(at: scratch) }
            let profile = CrossEncoderProfile.minilmL6
            let names = CoreAITwoAssetNames(artifactName: profile.artifactName)
            try FileManager.default.createSymbolicLink(at: scratch.appendingPathComponent(names.embed), withDestinationURL: embed)
            try FileManager.default.createSymbolicLink(at: scratch.appendingPathComponent(names.encode), withDestinationURL: encode)
            let vocab = scratch.appendingPathComponent("vocab.txt")
            try FileManager.default.createSymbolicLink(at: vocab, withDestinationURL: vocabSource)
            let tokenizer = try WordPieceTokenizer(contentsOf: vocab, vocabID: profile.modelID, maxTokens: 512)
            let inference = try await CoreAIPairInference(modelDirectory: scratch, profile: profile,
                                                           tokenizer: tokenizer, computeUnit: .neuralEngine)
            let scorer = ProviderPairScorer(profile: profile, inference: inference)
            let accounted = RuntimeAccountedPairScorer(
                scorer, allocation: RuntimeModelAllocationLease(id: "pair-dead", release: { _ in }))
            let hosted = CorpusKitHosting.HostedScorer(model: profile.modelID, scorer: accounted)
            #expect(inference.deadReason == nil)
            #expect(await hosted.isDead() == false)
            let gate = await (embedDies ? inference.embed.gate : inference.encode.gate)
            do {
                let _: Int = try await gate.run("prediction") { throw EncoderError.inferenceFailed("fixture") }
                Issue.record("expected the prediction to fail")
            } catch {}
            let expected = "\(profile.modelID): dead since prediction threw an error"
            #expect(gate.deadReason == expected)
            #expect(inference.deadReason == expected)
            #expect(scorer.deadReason == expected)
            #expect(accounted.deadReason == expected)
            #expect(await hosted.isDead())
        }
    }
}
#endif
