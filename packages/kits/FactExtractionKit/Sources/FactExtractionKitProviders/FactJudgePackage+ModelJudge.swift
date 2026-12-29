import CryptoKit
import FactExtractionKit
import Foundation
import ModelRuntimeKit

extension FactJudgePackage {
    static func modelJudge(directory: URL, files: [String: String], maxTokens: Int,
                           crossEncoder: CrossEncoderV2Manifest?, startChip: FactComputeUnit) throws -> any FactJudge {
        #if os(macOS) && canImport(CoreAI)
        let url = { (role: String) in directory.appendingPathComponent(files[role]!) }
        let tokenizer = try CrossEncoderTokenizer(url: url("tokenizer"))
        guard let fields = crossEncoder else {
            return CrossEncoderJudge(tokenizer: tokenizer,
                                     scorer: CoreAICrossEncoderScorer(asset: url("model"), maxTokens: maxTokens, preferring: startChip), maxTokens: maxTokens)
        }
        return CrossEncoderJudge(tokenizer: tokenizer,
                                 scorer: CoreAICrossEncoderV2Scorer(asset: url("model"), fields: fields, preferring: startChip),
                                 maxTokens: maxTokens, format: .chunkmaxV2, rungs: fields.rungs)
        #else
        throw FactExtractionError.invalidRequest("this build has no Core AI runtime for a model judge")
        #endif
    }
}
