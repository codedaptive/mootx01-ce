import Foundation
import Testing
import CoreAI
import CorpusKit
import ModelRuntimeKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

@Suite("Shape ladder", .scratchDirectory)
struct ShapeLadderTests {

    typealias Chunk = ShapeLadder.Chunk
    let product = CoreAISpanInferenceTests.product

    @Test("a shape parses from the export's name and nothing else does")
    func shapeNames() {
        #expect(InferenceShape(entrypointName: "r64_l128") == InferenceShape(rows: 64, length: 128))
        #expect(InferenceShape(rows: 16, length: 256).entrypointName == "r16_l256")
        for bad in ["main", "r_l32", "r0_l32", "r1_l", "r1l32", "x1_l32", "r1_l32x"] {
            #expect(InferenceShape(entrypointName: bad) == nil, Comment(rawValue: bad))
        }
    }

    @Test("the ladder is read from the asset's function names, smallest first, other names ignored")
    func ladderFromNames() throws {
        let ladder = try ShapeLadder(entrypointNames: CoreAISpanInferenceTests.productNames + ["main"])
        #expect(ladder.shapes.map(\.entrypointName) == ["r1_l32", "r1_l64", "r16_l128", "r64_l128", "r16_l256", "r1_l512"])
        #expect(ladder.smallest.entrypointName == "r1_l32" && ladder.maxRows == 64 && ladder.maxLength == 512)
        #expect(ladder == product)
        #expect(throws: EncoderError.self) { try ShapeLadder(entrypointNames: ["main"]) }
        #expect(throws: EncoderError.self) { try ShapeLadder(entrypointNames: []) }
    }

    @Test("a prefixed ladder reads only its prefix's names and names its functions with the prefix")
    func prefixedLadder() throws {
        let names = ["embed_r1_l32", "embed_r16_l128", "encode_r1_l32", "r1_l64", "main"]
        let embed = try ShapeLadder(entrypointNames: names, prefix: "embed_")
        #expect(embed.shapes == [InferenceShape(rows: 1, length: 32), InferenceShape(rows: 16, length: 128)])
        #expect(embed.entrypointName(for: InferenceShape(rows: 16, length: 128)) == "embed_r16_l128")
        #expect(throws: EncoderError.self) { try ShapeLadder(entrypointNames: ["encode_r1_l32", "r1_l32"], prefix: "embed_") }
        let bare = try ShapeLadder(entrypointNames: ["r1_l32"])
        #expect(bare.entrypointName(for: InferenceShape(rows: 1, length: 32)) == "r1_l32")
    }

    @Test("the smallest shape that holds a chunk: shortest length, then fewest rows")
    func smallestHoldingShape() {
        #expect(product.shape(holding: 1, length: 20) == InferenceShape(rows: 1, length: 32))
        #expect(product.shape(holding: 1, length: 33) == InferenceShape(rows: 1, length: 64))
        #expect(product.shape(holding: 1, length: 65) == InferenceShape(rows: 16, length: 128), "a lone input of 65 to 128 positions takes 16×128; 1×512 is for inputs above 256")
        #expect(product.shape(holding: 1, length: 257) == InferenceShape(rows: 1, length: 512))
        #expect(product.shape(holding: 2, length: 20) == InferenceShape(rows: 16, length: 128))
        #expect(product.shape(holding: 10, length: 100) == InferenceShape(rows: 16, length: 128))
        #expect(product.shape(holding: 16, length: 200) == InferenceShape(rows: 16, length: 256))
        #expect(product.shape(holding: 17, length: 100) == InferenceShape(rows: 64, length: 128))
        #expect(product.shape(holding: 2, length: 300) == nil, "nothing holds two inputs above 256")
        #expect(product.shape(holding: 65, length: 10) == nil)
        #expect(product.capacity(forLength: 128) == 64 && product.capacity(forLength: 129) == 16)
        #expect(product.capacity(forLength: 257) == 1 && product.capacity(forLength: 513) == 0)
    }

    @Test("a short query rides 1×32, a longer one 1×64")
    func queries() throws {
        #expect(try product.plan(tokenCounts: [20]) == [Chunk(indices: [0], shape: InferenceShape(rows: 1, length: 32))])
        #expect(try product.plan(tokenCounts: [50]) == [Chunk(indices: [0], shape: InferenceShape(rows: 1, length: 64))])
    }

    @Test("sixty-four spans of up to 128 positions ride one 64×128 chunk")
    func bulkSpans() throws {
        let counts = (0..<64).map { 3 + ($0 * 7) % 120 }
        let plan = try product.plan(tokenCounts: counts)
        #expect(plan.count == 1 && plan[0].shape == InferenceShape(rows: 64, length: 128))
        #expect(plan[0].indices.count == 64 && plan[0].indices.map { counts[$0] } == counts.sorted())
    }

    @Test("rerank pairs: sixteen within 128 ride 16×128; within 256 ride 16×256; above 256 ride 1×512 one at a time")
    func rerankPairs() throws {
        let within128 = try product.plan(tokenCounts: [Int](repeating: 100, count: 16))
        #expect(within128.count == 1 && within128[0].shape == InferenceShape(rows: 16, length: 128))
        var counts = [Int](repeating: 100, count: 13) + [200, 250, 90]
        let within256 = try product.plan(tokenCounts: counts)
        #expect(within256.count == 1 && within256[0].shape == InferenceShape(rows: 16, length: 256))
        counts = [Int](repeating: 100, count: 14) + [300, 400]
        let tail = try product.plan(tokenCounts: counts)
        #expect(tail.map(\.shape) == [
            InferenceShape(rows: 16, length: 128), InferenceShape(rows: 1, length: 512), InferenceShape(rows: 1, length: 512)])
        #expect(tail[0].indices.count == 14 && tail[1].indices == [14] && tail[2].indices == [15])
    }

    @Test("a long span in a drain chunk rides alone and the rest stay together, every result at its input's index")
    func longInputRidesAlone() async throws {
        var counts = (0..<64).map { 3 + ($0 * 7) % 20 }
        counts.insert(400, at: 31)
        var seen: [(count: Int, shape: InferenceShape)] = []
        let results = try await product.runPlanned(Array(counts.enumerated()), tokenCount: { $0.element }) { chunk, shape in
            seen.append((chunk.count, shape))
            return chunk.map { "item \($0.offset)" }
        }
        #expect(results == counts.indices.map { "item \($0)" })
        #expect(seen.count == 2)
        #expect(seen[0].count == 64 && seen[0].shape == InferenceShape(rows: 64, length: 128))
        #expect(seen[1].count == 1 && seen[1].shape == InferenceShape(rows: 1, length: 512))
    }

    @Test("an input longer than the asset's longest shape is inferenceFailed")
    func tooLongThrows() {
        #expect(throws: EncoderError.self) { try product.plan(tokenCounts: [10, 513]) }
    }

    @Test("a chunk that returns the wrong count is inferenceFailed")
    func wrongCountThrows() async {
        await #expect(throws: EncoderError.self) {
            _ = try await product.runPlanned([1, 2, 3], tokenCount: { $0 }) { chunk, _ in Array(chunk.dropLast()) }
        }
    }

    @Test("the plan for a batch is bounded by the ladder: no shape outside it is ever asked for")
    func planStaysOnTheLadder() throws {
        var seed: UInt64 = 11
        for _ in 0..<50 {
            let counts = (0..<Int.random(in: 1...100, using: &seed)).map { _ in Int.random(in: 0...512, using: &seed) }
            let plan = try product.plan(tokenCounts: counts)
            #expect(plan.flatMap(\.indices).sorted() == Array(counts.indices))
            for chunk in plan {
                #expect(product.shapes.contains(chunk.shape))
                #expect(chunk.indices.count <= chunk.shape.rows)
                #expect(chunk.indices.allSatisfy { max(1, counts[$0]) <= chunk.shape.length })
            }
        }
    }
}
