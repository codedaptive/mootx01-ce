import FactExtractionKit
import ModelRuntimeKit
import ModelRuntimeKitProviders

#if os(macOS) && canImport(CoreAI)
import CoreAI

/// How an Arctic graph takes its token ids and mask. A finder member's form
/// is read per length from its `main_l<L>` inputs (`member(_:length:tokenizer:)`):
/// there is no manifest key for it, so the asset itself says which form it
/// was exported in.
enum ArcticIDForm: Equatable, Sendable {
    /// The standalone selector: Int32 `input_ids` and Int32 `attention_mask`.
    case int32IDs
    /// A `vocab.txt` finder member: Int16 `input_ids` (its 30,522-token
    /// WordPiece vocabulary fits) and Float16 `attention_mask`.
    case int16IDs
    /// A finder member: Float16 `input_hi`, `input_lo` (id = hi * 256 + lo,
    /// `TokenIDSplit.hiLo`) and Float16 `attention_mask`.
    case float16HiLo

    static func standalone(_ inputs: [String: CoreAIValueDescription], length: Int) throws -> ArcticIDForm {
        let int32 = CoreAIValueDescription(shape: [1, length], scalar: .int32)
        guard inputs == ["input_ids": int32, "attention_mask": int32] else { throw RuntimeFailure.assetMismatch }
        return .int32IDs
    }

    static func member(_ inputs: [String: CoreAIValueDescription], length: Int,
                       tokenizer: ArcticMemberTokenizer.File) throws -> ArcticIDForm {
        let mask = CoreAIValueDescription(shape: [1, length], scalar: .float16)
        switch Set(inputs.keys) {
        case ["input_ids", "attention_mask"]
            where inputs["input_ids"] == CoreAIValueDescription(shape: [1, length], scalar: .int16) && inputs["attention_mask"] == mask:
            guard tokenizer == .vocabTxt else { throw RuntimeFailure.assetMismatch }
            return .int16IDs
        case ["input_hi", "input_lo", "attention_mask"] where inputs.values.allSatisfy { $0 == mask }:
            return .float16HiLo
        default:
            throw RuntimeFailure.assetMismatch
        }
    }

    /// The graph's inputs for one span's tokens, padded to `length` positions
    /// with `padTokenID`. Standalone callers use 512.
    ///
    /// - Throws: `RuntimeFailure.requestLimitExceeded` over `length` tokens;
    ///   `RuntimeFailure.inferenceFailed` for an id outside Int16 (`int16IDs`)
    ///   or outside 0...524_287, the hi/lo range (`float16HiLo`).
    func inputs(tokens: [Int32], padTokenID: Int32, length: Int) throws -> [String: NDArray] {
        guard tokens.count <= length else { throw RuntimeFailure.requestLimitExceeded }
        let ids = tokens + Array(repeating: padTokenID, count: length - tokens.count)
        let shape = [1, length]
        switch self {
        case .int32IDs:
            let mask = Array(repeating: Int32(1), count: tokens.count) + Array(repeating: Int32(0), count: length - tokens.count)
            return ["input_ids": NDArray(scalars: ids, shape: shape), "attention_mask": NDArray(scalars: mask, shape: shape)]
        case .int16IDs:
            return ["input_ids": NDArray(scalars: try EngineOutput.int16IDs(ids), shape: shape),
                    "attention_mask": NDArray(scalars: EngineOutput.mask(real: tokens.count, length: length), shape: shape)]
        case .float16HiLo:
            let planes = try TokenIDSplit.hiLo.float16Planes(ids.map { Int($0) })
            return ["input_hi": NDArray(scalars: planes[0], shape: shape), "input_lo": NDArray(scalars: planes[1], shape: shape),
                    "attention_mask": NDArray(scalars: EngineOutput.mask(real: tokens.count, length: length), shape: shape)]
        }
    }
}
#endif
