#if os(macOS) && canImport(CoreAI)
import Foundation
import Testing
import CorpusKit
import ModelRuntimeKitTestSupport
@testable import CorpusKitProviders

/// Opt-in check against the lab's two-asset fp16 CEM engine chain record.
/// MOOT_CEM_COREAI_EMBED_ASSET: embed model.aimodel directory (enables the suite)
/// MOOT_CEM_COREAI_ENCODE_ASSET: encode model.aimodel directory
/// MOOT_CEM_VOCAB: vocab.txt
///
/// make test-one DIR=packages/kits/CorpusKit/Tests/Integration/CorpusKitIntegrationTests/CEMCoreAILiveTests.swift GROUP=integration SWIFT_TEST_ARGS="--filter cemFp16ScoresTheRecordPairs"
@Suite("CEM fp16 Core AI live check",
       .enabled(if: ProcessInfo.processInfo.environment["MOOT_CEM_COREAI_EMBED_ASSET"] != nil))
struct CEMCoreAILiveTests {
    @Test func cemFp16ScoresTheRecordPairs() async throws {
        try await withSharedLockRunLimit(.seconds(600)) {
            let env = ProcessInfo.processInfo.environment
            let embed = URL(fileURLWithPath: try #require(env["MOOT_CEM_COREAI_EMBED_ASSET"]), isDirectory: true)
            let encode = URL(fileURLWithPath: try #require(env["MOOT_CEM_COREAI_ENCODE_ASSET"]), isDirectory: true)
            let vocabSource = URL(fileURLWithPath: try #require(env["MOOT_CEM_VOCAB"]))
            let scratch = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
            try FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
            defer { try? FileManager.default.removeItem(at: scratch) }
            let names = CoreAITwoAssetNames(artifactName: CrossEncoderProfile.minilmL6.artifactName)
            try FileManager.default.createSymbolicLink(at: scratch.appendingPathComponent(names.embed), withDestinationURL: embed)
            try FileManager.default.createSymbolicLink(at: scratch.appendingPathComponent(names.encode), withDestinationURL: encode)
            let vocab = scratch.appendingPathComponent("vocab.txt")
            try FileManager.default.createSymbolicLink(at: vocab, withDestinationURL: vocabSource)
            let tokenizer = try WordPieceTokenizer(contentsOf: vocab, vocabID: CrossEncoderProfile.minilmL6.modelID, maxTokens: 512)
            let inference = try await CoreAIPairInference(modelDirectory: scratch, profile: .minilmL6,
                                                           tokenizer: tokenizer, computeUnit: .neuralEngine)

            let records: [(query: String, span: String, ids: [Int32], types: [Int32], logit: Float)] = [
                ("Where did Bob move in 2024?", "Bob moved to Austin in March 2024 and started work at the lab.",
                 [101, 2073, 2106, 3960, 2693, 1999, 16798, 2549, 1029, 102, 3960, 2333, 2000, 5899, 1999, 2233,
                  16798, 2549, 1998, 2318, 2147, 2012, 1996, 6845, 1012, 102],
                 Array(repeating: 0, count: 10) + Array(repeating: 1, count: 16), 8.9375),
                ("What does the span encoder do?", "The span encoder turns each span into one vector for search.",
                 [101, 2054, 2515, 1996, 8487, 4372, 16044, 2099, 2079, 1029, 102, 1996, 8487, 4372, 16044, 2099,
                  4332, 2169, 8487, 2046, 2028, 9207, 2005, 3945, 1012, 102],
                 Array(repeating: 0, count: 11) + Array(repeating: 1, count: 15), 8.4921875),
                ("When is the release?", "We decided to ship the release on Friday because the tests passed.",
                 [101, 2043, 2003, 1996, 2713, 1029, 102, 2057, 2787, 2000, 2911, 1996, 2713, 2006, 5958, 2138,
                  1996, 5852, 2979, 1012, 102],
                 Array(repeating: 0, count: 7) + Array(repeating: 1, count: 14), 1.2314453125),
            ]
            for (index, record) in records.enumerated() {
                let tokens = inference.tokenizer.tokenizePair(record.query, record.span)
                #expect(tokens.ids == record.ids, "pair \(index) ids")
                #expect(tokens.tokenTypeIDs == record.types, "pair \(index) types")
            }
            let shapes = inference.ladder.shapes
            #expect(Set(shapes.map(\.entrypointName)) == Set(["r1_l32", "r1_l64", "r16_l128", "r64_l128", "r16_l256", "r1_l512"]))
            for shape in shapes {
                let tiled = (0..<shape.rows).map { row in
                    let record = records[row % records.count]
                    return PairTokens(ids: record.ids, tokenTypeIDs: record.types)
                }
                let batch = try CoreAIPairInference.batchInputs(pairs: tiled, shape: shape, padTokenID: tokenizer.padTokenID)
                let logits = try await inference.logits(for: batch)
                let expected = (0..<shape.rows).map { records[$0 % records.count].logit }
                let differences = zip(logits, expected).map { abs($0 - $1) }
                let line = try JSONSerialization.data(withJSONObject: [
                    "port": "swift", "function": shape.entrypointName, "logits": logits,
                    "max_abs_diff": differences.max() ?? 0, "decisions_same": logits.count == expected.count && logits.allSatisfy { $0 > 0 },
                ], options: [.sortedKeys])
                print("CEM_LIVE " + String(decoding: line, as: UTF8.self))
                #expect(logits.count == shape.rows, "\(shape.entrypointName) count")
                for (row, difference) in differences.enumerated() {
                    #expect(difference <= 0.05, "\(shape.entrypointName) row \(row)")
                }
                #expect(logits.allSatisfy { $0 > 0 }, "\(shape.entrypointName) decisions")
                if logits.count >= 3 {
                    #expect(logits[0] > logits[1] && logits[1] > logits[2], "\(shape.entrypointName) ranking")
                }
            }
            var textResults: [[Float]] = []
            for record in records {
                textResults.append(try await inference.logits(query: record.query, spans: [record.span]))
            }
            let textLogits = textResults.flatMap { $0 }
            let textDifferences = zip(textLogits, records.map(\.logit)).map { abs($0 - $1) }
            let line = try JSONSerialization.data(withJSONObject: [
                "port": "swift", "function": "texts", "logits": textLogits,
                "max_abs_diff": textDifferences.max() ?? 0,
                "decisions_same": textLogits.count == records.count && textLogits.allSatisfy { $0 > 0 },
            ], options: [.sortedKeys])
            print("CEM_LIVE " + String(decoding: line, as: UTF8.self))
            for (index, logits) in textResults.enumerated() {
                #expect(logits.count == 1, "text pair \(index) count")
            }
            for (index, difference) in textDifferences.enumerated() {
                #expect(difference <= 0.05, "text pair \(index)")
            }
            if let hold = ReceiptHold.duration(from: env["MOOT_RECEIPT_HOLD_SECONDS"]) {
                let shape = try #require(shapes.first { $0.entrypointName == "r1_l32" })
                let first = records[0]
                let batch = try CoreAIPairInference.batchInputs(
                    pairs: [PairTokens(ids: first.ids, tokenTypeIDs: first.types)], shape: shape, padTokenID: tokenizer.padTokenID)
                let clock = ContinuousClock()
                let end = clock.now.advanced(by: hold)
                while clock.now < end { _ = try await inference.logits(for: batch) }
            }
        }
    }
}
#endif
