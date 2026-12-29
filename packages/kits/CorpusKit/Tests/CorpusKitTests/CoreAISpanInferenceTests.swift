import Foundation
import Testing
import CoreAI
import CorpusKit
import ModelRuntimeKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

@Suite("CoreAISpanInference input planning")
struct CoreAISpanInferenceTests {
    @Test("rows pad onto the planned shape as Int16 ids and a Float16 mask, on the entrypoint of that shape")
    func rowsPadOntoTheShape() throws {
        let shape = InferenceShape(rows: 16, length: 128)
        let batch = CoreAISpanInference.batchInputs(
            tokenLists: [[101, 7592, 102], [101, 102], [101, 2088, 2003, 3835, 102]], shape: shape, padTokenID: 0)
        #expect(batch.rows == 3)
        #expect(batch.shape == shape && batch.entrypoint == "r16_l128")
        #expect(batch.ids.count == 16 * 128 && batch.mask.count == 16 * 128)
        #expect(Array(batch.ids[0..<5]) == [101, 7592, 102, 0, 0])
        #expect(Array(batch.mask[0..<5]) == [1, 1, 1, 0, 0])
        #expect(Array(batch.ids[128..<130]) == [101, 102] && Array(batch.mask[128..<131]) == [1, 1, 0])
        #expect(Array(batch.ids[256..<261]) == [101, 2088, 2003, 3835, 102])
        #expect(Array(batch.mask[256..<262]) == [1, 1, 1, 1, 1, 0])
        #expect(batch.mask[(3 * 128)...].allSatisfy { $0 == 0 }, "the padded rows are all mask 0")
        #expect(batch.ids[(3 * 128)...].allSatisfy { $0 == 0 }, "the padded rows are all pad")
    }

    @Test("an empty token list is one real row of masked pad positions on the smallest shape")
    func emptyListGetsPadPositions() throws {
        let plan = try Self.product.plan(tokenCounts: [0])
        #expect(plan == [ShapeLadder.Chunk(indices: [0], shape: InferenceShape(rows: 1, length: 32))])
        let batch = CoreAISpanInference.batchInputs(tokenLists: [[]], shape: plan[0].shape, padTokenID: 7)
        #expect(batch.rows == 1 && batch.entrypoint == "r1_l32")
        #expect(batch.ids == [Int16](repeating: 7, count: 32))
        #expect(batch.mask == [Float16](repeating: 0, count: 32))
    }

    @Test("a top-of-vocabulary id survives the Int16 input")
    func largestVocabularyIDFits() throws {
        let batch = CoreAISpanInference.batchInputs(
            tokenLists: [[101, 30521, 102]], shape: InferenceShape(rows: 1, length: 32), padTokenID: 0)
        #expect(Array(batch.ids[0..<3]) == [101, 30521, 102])
    }

    @Test("both apple manifests record an fp16 export whose shapes read as a ladder")
    func manifestsListTheEntrypoints() throws {
        // #filePath = …/packages/kits/CorpusKit/Tests/CorpusKitTests/<file>;
        // six components up is the repo root.
        var root = URL(fileURLWithPath: #filePath)
        for _ in 0..<6 { root = root.deletingLastPathComponent() }
        for name in ["encoder-models-arctic-v2-apple.json", "cross-encoder-models-apple.json"] {
            let url = root.appendingPathComponent("tools/encoder-models/\(name)")
            let json = try #require(try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [String: Any])
            let ext = try #require(json["ext"] as? [String: Any])
            let export = try #require(ext["coreai_export"] as? [String: Any], "\(name): no ext.coreai_export")
            #expect(export["dtype"] as? String == "float16", "\(name)")
            let shapes = try #require(export["shapes"] as? [String], "\(name): no shapes")
            let ladder = try ShapeLadder(entrypointNames: shapes)
            #expect(ladder.shapes.count == shapes.count, "\(name): every recorded shape is r<rows>_l<length>, once")
            #expect(ladder.maxLength == json["max_sequence"] as? Int, "\(name): the longest shape is the profile's max_sequence")
        }
    }

    @Test("token ids split into hi/lo Float16 planes on the planned shape", arguments: HiLoRow.all)
    func hiLoBatchInputs(row: HiLoRow) throws {
        guard let expected = row.expected else {
            #expect {
                try CoreAISpanInference.hiLoBatchInputs(tokenLists: row.tokenLists, shape: row.shape,
                                                        padTokenID: row.padTokenID)
            } throws: { error in
                guard case .inferenceFailed = error as? EncoderError else { return false }
                return true
            }
            return
        }
        let batch = try CoreAISpanInference.hiLoBatchInputs(tokenLists: row.tokenLists, shape: row.shape,
                                                            padTokenID: row.padTokenID)
        #expect(batch == expected, "\(row.name)")
    }
}
