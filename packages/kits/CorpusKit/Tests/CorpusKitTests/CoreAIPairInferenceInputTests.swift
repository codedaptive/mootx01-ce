import Testing
import Foundation
@testable import CorpusKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

@Suite("CoreAIPairInference batch input planning", .scratchDirectory)
struct CoreAIPairInferenceInputTests {

    @Test("the accounting wrapper reports the scorer's placement and forwards the re-attempt")
    func accountedScorerForwardsPlacement() async {
        struct Placed: PairInference {
            var backend: String { "placed" }
            func logits(query: String, spans: [String]) async throws -> [Float] { [] }
            func computePlacement() async -> ComputePlacement? { .fallback(.gpu, reason: "busy") }
        }
        let wrapped = RuntimeAccountedPairScorer(
            ProviderPairScorer(profile: .minilmL6, inference: Placed()),
            allocation: RuntimeModelAllocationLease(id: "placed", release: { _ in }))
        #expect(await wrapped.computePlacement() == .fallback(.gpu, reason: "busy"))
    }

    @Test("rows pad onto the planned shape: ids split hi/lo with [PAD], segments 0, mask 0, padded rows all zero")
    func rowsPadOntoTheShape() throws {
        // 16798 = 65 * 256 + 158 and 2073 = 8 * 256 + 25.
        let long = PairTokens(ids: [101, 16798, 102, 2073, 102], tokenTypeIDs: [0, 0, 0, 1, 1])
        let short = PairTokens(ids: [101, 102, 3, 102], tokenTypeIDs: [0, 0, 1, 1])
        let shape = InferenceShape(rows: 16, length: 128)
        let batch = try CoreAIPairInference.batchInputs(pairs: [long, short], shape: shape, padTokenID: 0)
        #expect(batch.rows == 2 && batch.shape == shape)
        #expect([batch.hi.count, batch.lo.count, batch.types.count, batch.mask.count] == [Int](repeating: 16 * 128, count: 4))
        #expect(Array(batch.hi[0..<6]) == [0, 65, 0, 8, 0, 0] as [Float16])
        #expect(Array(batch.lo[0..<6]) == [101, 158, 102, 25, 102, 0] as [Float16])
        #expect(Array(batch.types[0..<6]) == [0, 0, 0, 1, 1, 0] as [Float16])
        #expect(Array(batch.mask[0..<6]) == [1, 1, 1, 1, 1, 0] as [Float16])
        #expect(Array(batch.hi[128..<133]) == [0, 0, 0, 0, 0] as [Float16])
        #expect(Array(batch.lo[128..<133]) == [101, 102, 3, 102, 0] as [Float16])
        #expect(Array(batch.types[128..<133]) == [0, 0, 1, 1, 0] as [Float16])
        #expect(Array(batch.mask[128..<133]) == [1, 1, 1, 1, 0] as [Float16])
        for plane in [batch.hi, batch.lo, batch.types, batch.mask] {
            #expect(plane[256...].allSatisfy { $0 == 0 }, "rows past the chunk are all pad and mask 0")
        }
        // The digits are the values 65 and 158, not the fp16 bit patterns 65 and 158.
        #expect(batch.hi[1] == Float16(65) && batch.lo[1] == Float16(158))
        #expect(batch.hi[1] != Float16(bitPattern: 65) && batch.lo[1] != Float16(bitPattern: 158))
    }

    @Test("a long pair's segment ids and mask end where its tokens end")
    func segmentsFollowTheTokens() throws {
        let long = PairTokens(ids: [Int32](repeating: 9, count: 200), tokenTypeIDs: [Int32](repeating: 1, count: 200))
        let batch = try CoreAIPairInference.batchInputs(
            pairs: [long], shape: InferenceShape(rows: 1, length: 512), padTokenID: 0)
        #expect(batch.lo.count == 512 && batch.lo[199] == 9 && batch.lo[200] == 0)
        #expect(batch.types[199] == 1 && batch.types[200] == 0 && batch.mask[199] == 1 && batch.mask[200] == 0)
    }

    @Test("an empty pair is one real row of masked pad positions, the pad id split hi/lo")
    func emptyPair() throws {
        // Pad id 300 = 1 * 256 + 44.
        let batch = try CoreAIPairInference.batchInputs(
            pairs: [PairTokens(ids: [], tokenTypeIDs: [])], shape: InferenceShape(rows: 1, length: 32), padTokenID: 300)
        #expect(batch.rows == 1)
        #expect(batch.hi == [Float16](repeating: 1, count: 32) && batch.lo == [Float16](repeating: 44, count: 32))
        #expect(batch.mask == [Float16](repeating: 0, count: 32) && batch.types == [Float16](repeating: 0, count: 32))
    }

    @Test("ids split up to 524_287 (hi 2047, lo 255); 524_288 is refused as inferenceFailed")
    func idRangeOfTheHiLoForm() throws {
        let shape = InferenceShape(rows: 1, length: 2)
        let top = try CoreAIPairInference.batchInputs(
            pairs: [PairTokens(ids: [524_287], tokenTypeIDs: [0])], shape: shape, padTokenID: 0)
        #expect(top.hi[0] == 2047 && top.lo[0] == 255)
        let error = #expect(throws: EncoderError.self) {
            try CoreAIPairInference.batchInputs(
                pairs: [PairTokens(ids: [524_288], tokenTypeIDs: [0])], shape: shape, padTokenID: 0)
        }
        guard case .inferenceFailed = error else {
            Issue.record("expected inferenceFailed, got \(String(describing: error))"); return
        }
    }

    @Test("the two assets' ladders must carry the same shapes; the embed ladder is kept")
    func matchedShapes() throws {
        let shapes = [InferenceShape(rows: 1, length: 32), InferenceShape(rows: 16, length: 128)]
        let embed = ShapeLadder(shapes: shapes, prefix: "embed_")
        let matched = try CoreAIPairInference.matchedShapes(
            embed: embed, encode: ShapeLadder(shapes: shapes.reversed(), prefix: "encode_"))
        #expect(matched.prefix == "embed_" && matched.shapes == shapes)
        let error = #expect(throws: EncoderError.self) {
            try CoreAIPairInference.matchedShapes(
                embed: embed, encode: ShapeLadder(shapes: [InferenceShape(rows: 1, length: 32)], prefix: "encode_"))
        }
        guard case .loadFailed = error else {
            Issue.record("expected loadFailed, got \(String(describing: error))"); return
        }
    }
}
