#if os(macOS) && canImport(CoreAI)
import Foundation
import Testing
import CorpusKit
import ModelRuntimeKit
@testable import CorpusKitProviders

extension CoreAISpanLeakLiveTests {
    enum Form: String, CaseIterable {
        case twoAsset, oneAsset

        static var available: [Form] {
            let env = ProcessInfo.processInfo.environment
            return allCases.filter { form in
                switch form {
                case .twoAsset: env["MOOT_VEA_COREAI_EMBED_ASSET"] != nil
                case .oneAsset: env["MOOT_SPAN_COREAI_ASSET"] != nil
                }
            }
        }

        var opensPerAttempt: Int {
            switch self {
            case .twoAsset: 2
            case .oneAsset: 1
            }
        }
    }

    func withScratch<T>(_ form: Form, _ body: (URL, WordPieceTokenizer) async throws -> T) async throws -> T {
        let env = ProcessInfo.processInfo.environment
        let source = URL(fileURLWithPath: try #require(env["MOOT_VEA_VOCAB"]))
        let scratch = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: scratch) }
        let artifact = spanArtifactName(for: EncoderModelSeed.modelID)
        switch form {
        case .twoAsset:
            let embed = URL(fileURLWithPath: try #require(env["MOOT_VEA_COREAI_EMBED_ASSET"]), isDirectory: true)
            let encode = URL(fileURLWithPath: try #require(env["MOOT_VEA_COREAI_ENCODE_ASSET"]), isDirectory: true)
            let names = CoreAITwoAssetNames(artifactName: artifact)
            try FileManager.default.createSymbolicLink(at: scratch.appendingPathComponent(names.embed), withDestinationURL: embed)
            try FileManager.default.createSymbolicLink(at: scratch.appendingPathComponent(names.encode), withDestinationURL: encode)
            try FileManager.default.createDirectory(at: scratch.appendingPathComponent(artifact + ".aimodel"),
                                                    withIntermediateDirectories: true)
        case .oneAsset:
            let asset = URL(fileURLWithPath: try #require(env["MOOT_SPAN_COREAI_ASSET"]), isDirectory: true)
            try FileManager.default.createSymbolicLink(at: scratch.appendingPathComponent(artifact + ".aimodel"),
                                                      withDestinationURL: asset)
        }
        let vocab = scratch.appendingPathComponent("vocab.txt")
        try FileManager.default.createSymbolicLink(at: vocab, withDestinationURL: source)
        let tokenizer = try WordPieceTokenizer(contentsOf: vocab, vocabID: EncoderModelSeed.modelID, maxTokens: 512)
        let compiles = await ModelCompileAhead.compile(
            model: CorpusKitHosting.arcticSpec.modelID, units: [.neuralEngine], announce: { _, _ in }
        ) { _ in _ = try await load(scratch, tokenizer) }
        let outcome = try #require(compiles.first?.outcome)
        print(try ProcessCoreAICensus.take().line("\(form.rawValue).compiled", compileOutcome: String(describing: outcome)))
        try #require(outcome == .compiled || outcome == .alreadyCompiled, "engine compile failed: \(outcome)")
        return try await body(scratch, tokenizer)
    }

    func load(_ scratch: URL, _ tokenizer: WordPieceTokenizer) async throws -> CoreAISpanInference {
        let inference = try await CoreAISpanInference(modelDirectory: scratch, spec: CorpusKitHosting.arcticSpec,
                                                       tokenizer: tokenizer, computeUnit: .neuralEngine)
        let placement = await inference.computePlacement()
        try #require(placement == .neuralEngine, "the leak check measures the Neural Engine; loaded on \(String(describing: placement))")
        return inference
    }

    func loadRunAndDrop(_ scratch: URL, _ tokenizer: WordPieceTokenizer) async throws {
        let inference = try await load(scratch, tokenizer)
        _ = try await inference.pooledBatch(["small blue bird", "the quick fox", "a quiet river"])
    }

    func entrypoints(_ inference: CoreAISpanInference) async throws -> [String: Int] {
        switch inference.models {
        case .oneAsset(let model):
            return ["entrypoints": await model.functions.count]
        case let .twoAsset(embed, encode):
            return ["embedEntrypoints": await embed.functions.count, "encodeEntrypoints": await encode.functions.count]
        }
    }

    struct Generator {
        var state: UInt64 = 0x12345678
        mutating func next(_ limit: Int) -> Int {
            state = state &* 6364136223846793005 &+ 1442695040888963407
            return Int((state >> 32) % UInt64(limit))
        }
        mutating func batch() -> [String] {
            let words = ["the", "small", "blue", "bird", "river", "quiet", "forest", "stone", "walk", "light"]
            return (0..<(1 + next(64))).map { _ in
                (0..<(1 + next(300))).map { _ in words[next(words.count)] }.joined(separator: " ")
            }
        }
    }
}
#endif
