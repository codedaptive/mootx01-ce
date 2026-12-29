import Foundation
import Testing
import CoreAI
import CorpusKit
import ModelRuntimeKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

@Suite("fp16 output conversion", .scratchDirectory)
struct Float16OutputTests {

    @Test("a rank-2 fp16 output reads row-major as Float")
    func rankTwo() throws {
        let array = NDArray(scalars: [Float16(0.5), -1.25, 2, 0, 3.5, -0.125], shape: [2, 3])
        let out = try CoreAIEntrypointModel.floats(from: array, named: "pooled", modelID: "m")
        #expect(out.shape == [2, 3])
        #expect(out.values == [0.5, -1.25, 2, 0, 3.5, -0.125])
    }

    @Test("a rank-1 fp16 output reads as Float")
    func rankOne() throws {
        let array = NDArray(scalars: [Float16(8.0859375), -11.25], shape: [2])
        let out = try CoreAIEntrypointModel.floats(from: array, named: "logits", modelID: "m")
        #expect(out.shape == [2] && out.values == [8.0859375, -11.25])
    }

    @Test("a rank-4 fp16 output reads row-major as Float with its shape")
    func rankFour() throws {
        let array = NDArray(scalars: [Float16(1), -2, 0.5, 4, -0.25, 6, 7.5, -8], shape: [2, 2, 1, 2])
        let out = try CoreAIEntrypointModel.floats(from: array, named: "embeddings", modelID: "m")
        #expect(out.shape == [2, 2, 1, 2])
        #expect(out.values == [1, -2, 0.5, 4, -0.25, 6, 7.5, -8])
    }

    @Test("a float32 output is inferenceFailed: the asset is not the fp16 export")
    func float32Rejected() {
        let array = NDArray(scalars: [Float(1), 2], shape: [2])
        #expect(throws: EncoderError.self) {
            _ = try CoreAIEntrypointModel.floats(from: array, named: "logits", modelID: "m")
        }
    }
}
