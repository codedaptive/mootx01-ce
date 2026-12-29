#if os(macOS) && canImport(CoreAI)
import Foundation
import Testing
import CorpusKit
import CorpusKitTestSupport
@testable import CorpusKitProviders

/// MOOT_VEA_COREAI_EMBED_ASSET: embed model.aimodel directory (enables the suite)
/// MOOT_VEA_COREAI_ENCODE_ASSET: encode model.aimodel directory
/// MOOT_VEA_VOCAB: vocab.txt
@Suite("VEA fp16 Core AI live check",
       .enabled(if: ProcessInfo.processInfo.environment["MOOT_VEA_COREAI_EMBED_ASSET"] != nil))
struct VEACoreAILiveTests {
    @Test func veaFp16PoolsTheRecordTexts() async throws {
        try await withSharedLockRunLimit(.seconds(600)) {
            let env = ProcessInfo.processInfo.environment
            let embed = URL(fileURLWithPath: try #require(env["MOOT_VEA_COREAI_EMBED_ASSET"]), isDirectory: true)
            let encode = URL(fileURLWithPath: try #require(env["MOOT_VEA_COREAI_ENCODE_ASSET"]), isDirectory: true)
            let vocabSource = URL(fileURLWithPath: try #require(env["MOOT_VEA_VOCAB"]))
            let scratch = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
            try FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
            defer { try? FileManager.default.removeItem(at: scratch) }
            let artifact = spanArtifactName(for: EncoderModelSeed.modelID)
            let names = CoreAITwoAssetNames(artifactName: artifact)
            try FileManager.default.createSymbolicLink(at: scratch.appendingPathComponent(names.embed), withDestinationURL: embed)
            try FileManager.default.createSymbolicLink(at: scratch.appendingPathComponent(names.encode), withDestinationURL: encode)
            try FileManager.default.createDirectory(at: scratch.appendingPathComponent(artifact + ".aimodel"),
                                                    withIntermediateDirectories: true)
            let vocab = scratch.appendingPathComponent("vocab.txt")
            try FileManager.default.createSymbolicLink(at: vocab, withDestinationURL: vocabSource)
            let tokenizer = try WordPieceTokenizer(contentsOf: vocab, vocabID: EncoderModelSeed.modelID, maxTokens: 512)
            let inference = try await CoreAISpanInference(modelDirectory: scratch, spec: CorpusKitHosting.arcticSpec,
                                                           tokenizer: tokenizer, computeUnit: .neuralEngine)

            for (index, text) in Self.texts.enumerated() {
                #expect(tokenizer.tokenize(text) == Self.ids[index], "text \(index) ids")
            }
            let shapes = inference.ladder.shapes
            #expect(Set(shapes) == Set([
                InferenceShape(rows: 1, length: 32), InferenceShape(rows: 1, length: 64),
                InferenceShape(rows: 1, length: 512), InferenceShape(rows: 16, length: 128),
                InferenceShape(rows: 16, length: 256), InferenceShape(rows: 64, length: 128),
            ]))
            var decoded: [String: [[Float]]] = [:]
            for (name, encoded) in Self.references {
                let bytes = [UInt8](try #require(Data(base64Encoded: encoded)))
                try #require(bytes.count == 3 * 384 * 2)
                let halves: [Float16] = stride(from: 0, to: bytes.count, by: 2).map { offset in
                    Float16(bitPattern: UInt16(bytes[offset]) | (UInt16(bytes[offset + 1]) << 8))
                }
                let floats = halves.map(Float.init)
                decoded[name] = (0..<3).map { Array(floats[($0 * 384)..<(($0 + 1) * 384)]) }
            }
            for shape in shapes {
                let expected = try #require(decoded[shape.entrypointName])
                let tiled = (0..<shape.rows).map { Self.ids[$0 % Self.ids.count] }
                let batch = try CoreAISpanInference.hiLoBatchInputs(tokenLists: tiled, shape: shape,
                                                                   padTokenID: tokenizer.padTokenID)
                let vectors = try await inference.pooled(for: batch)
                try #require(vectors.count == shape.rows, "\(shape.entrypointName) row count")
                var cosines: [Double] = []
                for (row, vector) in vectors.enumerated() {
                    try #require(vector.count == 384, "\(shape.entrypointName) row \(row) dimension")
                    let value = cosine(vector, expected[row % 3])
                    cosines.append(value)
                    #expect(value >= 0.9997, "\(shape.entrypointName) row \(row) cosine \(value)")
                }
                let line = try JSONSerialization.data(withJSONObject: [
                    "port": "swift", "function": shape.entrypointName, "worst_cosine": cosines.min() ?? 0,
                    "rows": shape.rows,
                ], options: [.sortedKeys])
                print("VEA_LIVE " + String(decoding: line, as: UTF8.self))
            }
            let vectors = try await inference.pooledBatch(Self.texts)
            try #require(vectors.count == 3, "texts row count")
            let expected = try #require(decoded["r1_l32"])
            var cosines: [Double] = []
            for (row, vector) in vectors.enumerated() {
                try #require(vector.count == 384, "text \(row) dimension")
                let value = cosine(vector, expected[row])
                cosines.append(value)
                #expect(value >= 0.9997, "text \(row) cosine \(value)")
            }
            let line = try JSONSerialization.data(withJSONObject: [
                "port": "swift", "function": "texts", "worst_cosine": cosines.min() ?? 0,
            ], options: [.sortedKeys])
            print("VEA_LIVE " + String(decoding: line, as: UTF8.self))
        }
    }

    @Test("a dead Core AI span asset propagates its reason", arguments: [true, false])
    func spanDeadReason(embedDies: Bool) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let env = ProcessInfo.processInfo.environment
            let embed = URL(fileURLWithPath: try #require(env["MOOT_VEA_COREAI_EMBED_ASSET"]), isDirectory: true)
            let encode = URL(fileURLWithPath: try #require(env["MOOT_VEA_COREAI_ENCODE_ASSET"]), isDirectory: true)
            let vocabSource = URL(fileURLWithPath: try #require(env["MOOT_VEA_VOCAB"]))
            let scratch = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
            try FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
            defer { try? FileManager.default.removeItem(at: scratch) }
            let artifact = spanArtifactName(for: EncoderModelSeed.modelID)
            let names = CoreAITwoAssetNames(artifactName: artifact)
            try FileManager.default.createSymbolicLink(at: scratch.appendingPathComponent(names.embed), withDestinationURL: embed)
            try FileManager.default.createSymbolicLink(at: scratch.appendingPathComponent(names.encode), withDestinationURL: encode)
            try FileManager.default.createDirectory(at: scratch.appendingPathComponent(artifact + ".aimodel"),
                                                    withIntermediateDirectories: true)
            let vocab = scratch.appendingPathComponent("vocab.txt")
            try FileManager.default.createSymbolicLink(at: vocab, withDestinationURL: vocabSource)
            let tokenizer = try WordPieceTokenizer(contentsOf: vocab, vocabID: EncoderModelSeed.modelID, maxTokens: 512)
            let inference = try await CoreAISpanInference(modelDirectory: scratch, spec: CorpusKitHosting.arcticSpec,
                                                           tokenizer: tokenizer, computeUnit: .neuralEngine)
            let encoder = ProviderSpanEncoder(spec: CorpusKitHosting.arcticSpec, inference: inference)
            let accounted = RuntimeAccountedSpanEncoder(
                encoder, allocation: RuntimeModelAllocationLease(id: "span-dead", release: { _ in }))
            let hosted = CorpusKitHosting.HostedEncoder(model: EncoderModelSeed.modelID, encoder: accounted)
            #expect(inference.deadReason == nil)
            #expect(await hosted.isDead() == false)
            guard case .twoAsset(let embedModel, let encodeModel) = inference.models else {
                Issue.record("expected a two-asset span model")
                return
            }
            let gate = await (embedDies ? embedModel.gate : encodeModel.gate)
            do {
                let _: Int = try await gate.run("prediction") { throw EncoderError.inferenceFailed("fixture") }
                Issue.record("expected the prediction to fail")
            } catch {}
            let expected = "\(EncoderModelSeed.modelID): dead since prediction threw an error"
            #expect(gate.deadReason == expected)
            #expect(inference.deadReason == expected)
            #expect(encoder.deadReason == expected)
            #expect(accounted.deadReason == expected)
            #expect(await hosted.isDead())
        }
    }

    private func cosine(_ actual: [Float], _ expected: [Float]) -> Double {
        let pairs = zip(actual, expected).map { (Double($0), Double($1)) }
        let dot = pairs.reduce(0.0) { $0 + $1.0 * $1.1 }
        let left = pairs.reduce(0.0) { $0 + $1.0 * $1.0 }
        let right = pairs.reduce(0.0) { $0 + $1.1 * $1.1 }
        return dot / (left * right).squareRoot()
    }
}
#endif
