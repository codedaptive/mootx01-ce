import FactExtractionKit
import Foundation
import ModelRuntimeKit

public struct GliclassPromptEncoder: Sendable {
    public let tokens: GliclassPromptTokens
    private let encode: @Sendable (String) -> [Int32]

    public init(tokenizerURL: URL) throws {
        guard let data = try? Data(contentsOf: tokenizerURL),
              let root = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any] else {
            throw RuntimeFailure.assetMismatch
        }
        tokens = try GliclassPromptTokens(tokenizerJSON: root)
        if Self.isByteLevelShape(root) {
            guard let tokenizer = try? NuExtractQwenTokenizer(tokenizerJSON: tokenizerURL, byteLevel: true) else {
                throw RuntimeFailure.assetMismatch
            }
            encode = { tokenizer.encode($0) }
        } else {
            let tokenizer = try GliclassMetaspaceTokenizer(tokenizerJSON: root, exact: ExactJSON.parse(Array(data)))
            encode = { tokenizer.encode($0) }
        }
    }

    public func ids(labels: [String], text: String) -> [Int32] {
        let prompt = labels.map { "<<LABEL>>" + $0 }.joined() + "<<SEP>>" + text
        return [tokens.open] + encode(prompt) + [tokens.close]
    }

    private static func isByteLevelShape(_ root: [String: Any]) -> Bool {
        guard (root["model"] as? [String: Any])?["type"] as? String == "BPE",
              (root["pre_tokenizer"] as? [String: Any])?["type"] as? String == "ByteLevel" else { return false }
        switch root["normalizer"] {
        case nil, is NSNull: return true
        case let normalizer as [String: Any]: return normalizer["type"] as? String == "NFC"
        default: return false
        }
    }
}
