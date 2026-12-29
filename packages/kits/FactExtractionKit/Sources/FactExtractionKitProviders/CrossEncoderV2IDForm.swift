import FactExtractionKit
import ModelRuntimeKit
import ModelRuntimeKitProviders

enum CrossEncoderV2IDForm: Equatable, Sendable {
    /// `input_ids` int32 [1, R]: the int4 packages.
    case inputIDs
    /// `input_hi` and `input_lo` float16 [1, R], id = hi * 256 + lo: the fp16
    /// packages, whose Neural Engine graph refuses int32 inputs.
    case hiLo

    static func detect(_ inputs: [String: CoreAIValueDescription], length: Int) -> CrossEncoderV2IDForm? {
        let row = [1, length]
        switch Set(inputs.keys) {
        case ["input_ids"]:
            return inputs["input_ids"] == CoreAIValueDescription(shape: row, scalar: .int32) ? .inputIDs : nil
        case ["input_hi", "input_lo"]:
            return inputs.values.allSatisfy { $0 == CoreAIValueDescription(shape: row, scalar: .float16) } ? .hiLo : nil
        default:
            return nil
        }
    }

    /// The hi and lo planes of `ids` (`TokenIDSplit.hiLo`), each digit an
    /// exact Float16.
    ///
    /// - Throws: `FactExtractionError.inferenceFailed` when an id is outside
    ///   0...524_287, the range `TokenIDSplit.hiLo` accepts.
    static func planes(_ ids: [Int32]) throws -> (hi: [Float16], lo: [Float16]) {
        let planes: [[Float16]]
        do {
            planes = try TokenIDSplit.hiLo.float16Planes(ids.map { Int($0) })
        } catch {
            throw FactExtractionError.inferenceFailed("cross-encoder judge token id is outside 0...524_287, the hi/lo form's range")
        }
        return (planes[0], planes[1])
    }
}
