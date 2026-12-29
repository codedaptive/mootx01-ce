import ModelRuntimeKit
import CorpusKit

extension CoreAISpanInference {

    struct HiLoBatchInputs: Equatable {
        let rows: Int
        let shape: InferenceShape
        let hi: [Float16]
        let lo: [Float16]
        let mask: [Float16]
    }

    static func hiLoBatchInputs(tokenLists: [[Int32]], shape: InferenceShape, padTokenID: Int32) throws -> HiLoBatchInputs {
        let length = shape.length
        var ids = [Int](repeating: Int(padTokenID), count: shape.cells)
        var mask = [Float16](repeating: 0, count: shape.cells)
        for (row, tokens) in tokenLists.enumerated() {
            let base = row * length
            for (i, token) in tokens.enumerated() {
                ids[base + i] = Int(token)
                mask[base + i] = 1
            }
        }
        let planes: [[Float16]]
        do {
            planes = try TokenIDSplit.hiLo.float16Planes(ids)
        } catch {
            throw EncoderError.inferenceFailed("a token id is outside 0...524_287, the hi/lo form's range")
        }
        return HiLoBatchInputs(rows: tokenLists.count, shape: shape, hi: planes[0], lo: planes[1], mask: mask)
    }
}
