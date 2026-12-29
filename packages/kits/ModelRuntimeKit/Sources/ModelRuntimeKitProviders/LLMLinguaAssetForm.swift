#if (os(macOS) || os(iOS)) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit

/// The two LLMLingua-2 Core AI export forms, chosen by the descriptor's precision.
enum LLMLinguaAssetForm: Equatable, Sendable {
    /// w8a16 or fp32: one `main` entry point taking Int32 `input_ids`,
    /// `attention_mask` and `token_type_ids` [1, 512] and returning float32
    /// `logits` [1, 512, 2]. Int32 inputs and float32 activations keep this
    /// graph off the Neural Engine, so it loads with the GPU preference.
    case singleGraph
    /// fp16 Neural Engine export (the model lab's fp16 ane-form export):
    /// `embed_l512` maps Float16 `input_hi` and `input_lo` [1, 512] to fp16
    /// `embeddings` [1, 512, hidden], where each id is `hi * 256 + lo`
    /// (`TokenIDSplit.hiLo`). The ids go in as two digits because the Neural
    /// Engine refuses Int32 inputs and both vocabularies (about 120,000 and
    /// 250,002) exceed the integers one Float16 holds exactly; each digit is
    /// at most 2047, which Float16 holds exactly. The lab's stack sample shows
    /// `embed_l512` running on the engine. `encode_l512` takes the embeddings
    /// and a Float16 `attention_mask` [1, 512] and returns `keep_logit`
    /// [1, 512] fp16, the keep logit minus the drop logit. It is the logit
    /// difference, not the probability, because fp16 steps by about 0.0005
    /// near 1.0 and would tie tokens the scorer ranks against each other.
    /// `encode_l512` masks with a finite -1e4 because fp16 tops out at 65,504
    /// and the usual finfo.min mask overflows to NaN.
    case neuralEngineSplit

    init?(precision: String) {
        switch precision {
        case "w8a16", "fp32": self = .singleGraph
        case "fp16": self = .neuralEngineSplit
        default: return nil
        }
    }
}
#endif
