import Foundation
import Testing
import CoreAI
import CorpusKit
import ModelRuntimeKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

extension CoreAISpanInferenceTests {
    /// The product's six shapes, as an asset's function
    /// names list them, in no particular order.
    static let productNames = ["r16_l128", "r1_l512", "r1_l32", "r64_l128", "r16_l256", "r1_l64"]

    static let product = try! ShapeLadder(entrypointNames: productNames)
}

struct HiLoRow: Sendable, CustomTestStringConvertible {
    let name: String
    let tokenLists: [[Int32]]
    let shape: InferenceShape
    let padTokenID: Int32
    let expected: CoreAISpanInference.HiLoBatchInputs?

    var testDescription: String { name }

    static let r1l32 = InferenceShape(rows: 1, length: 32)
    static let r2l32 = InferenceShape(rows: 2, length: 32)

    static func padded(_ head: [Float16], _ fill: Float16, to count: Int) -> [Float16] {
        head + [Float16](repeating: fill, count: count - head.count)
    }

    static let all: [HiLoRow] = [
        HiLoRow(name: "ids split into base-256 digits", tokenLists: [[101, 3960, 102]], shape: r1l32, padTokenID: 0,
                expected: .init(rows: 1, shape: r1l32, hi: padded([0, 15, 0], 0, to: 32),
                                lo: padded([101, 120, 102], 0, to: 32), mask: padded([1, 1, 1], 0, to: 32))),
        HiLoRow(name: "a top-of-vocabulary id", tokenLists: [[30521]], shape: r1l32, padTokenID: 0,
                expected: .init(rows: 1, shape: r1l32, hi: padded([119], 0, to: 32),
                                lo: padded([57], 0, to: 32), mask: padded([1], 0, to: 32))),
        HiLoRow(name: "rows past the chunk are all pad and mask 0", tokenLists: [[5]], shape: r2l32, padTokenID: 300,
                expected: .init(rows: 1, shape: r2l32, hi: padded([0], 1, to: 64),
                                lo: padded([5], 44, to: 64), mask: padded([1], 0, to: 64))),
        HiLoRow(name: "an empty list is a real row of masked pad", tokenLists: [[]], shape: r1l32, padTokenID: 7,
                expected: .init(rows: 1, shape: r1l32, hi: padded([], 0, to: 32),
                                lo: padded([], 7, to: 32), mask: padded([], 0, to: 32))),
        HiLoRow(name: "an id outside 0...524_287 is inferenceFailed", tokenLists: [[600_000]], shape: r1l32,
                padTokenID: 0, expected: nil),
    ]
}
