import Foundation
import ModelRuntimeKit

struct GliclassMetaspaceTokenizer: Sendable {
    struct Merge: Sendable { let rank: Int; let id: Int32 }

    static let replacement: Unicode.Scalar = "\u{2581}"

    let vocab: [[UInt8]: Int32]
    let merges: [UInt64: Merge]
    let byteIDs: [Int32?]
    let unkID: Int32
    let specials: [NuExtractQwenTokenizer.AddedToken]

    init(tokenizerJSON root: [String: Any], exact: ExactJSON) throws {
        guard Self.isMetaspaceShape(root), let unk = (root["model"] as? [String: Any])?["unk_token"] as? String,
              case .object(let rawVocab)? = exact.member("model")?.member("vocab"),
              case .array(let rawMerges)? = exact.member("model")?.member("merges") else {
            throw RuntimeFailure.assetMismatch
        }
        var vocab: [[UInt8]: Int32] = [:]
        vocab.reserveCapacity(rawVocab.count)
        for entry in rawVocab {
            guard case .scalar(let raw) = entry.value, let id = Int32(String(decoding: raw, as: UTF8.self)), id >= 0 else {
                throw RuntimeFailure.assetMismatch
            }
            vocab[entry.key] = id
        }
        guard let unkID = vocab[Array(unk.utf8)] else { throw RuntimeFailure.assetMismatch }
        self.vocab = vocab
        self.unkID = unkID
        merges = try Self.mergeTable(rawMerges, vocab: vocab)
        byteIDs = (0...255).map { vocab[Array(String(format: "<0x%02X>", $0).utf8)] }
        specials = try Self.addedTokens(root["added_tokens"])
    }

    static func key(_ left: Int32, _ right: Int32) -> UInt64 {
        UInt64(UInt32(bitPattern: left)) << 32 | UInt64(UInt32(bitPattern: right))
    }

    private static func isMetaspaceShape(_ root: [String: Any]) -> Bool {
        let normalizer: NSDictionary = ["type": "Replace", "pattern": ["String": " "], "content": "\u{2581}"]
        let preTokenizer: NSDictionary = ["type": "Metaspace", "replacement": "\u{2581}", "prepend_scheme": "always", "split": true]
        guard root["normalizer"] as? NSDictionary == normalizer, root["pre_tokenizer"] as? NSDictionary == preTokenizer,
              let model = root["model"] as? [String: Any], model["type"] as? String == "BPE",
              model["byte_fallback"] as? Bool == true, model["fuse_unk"] as? Bool == true else { return false }
        return ["dropout", "continuing_subword_prefix", "end_of_word_suffix"].allSatisfy { model[$0] == nil || model[$0] is NSNull }
    }

    private static func mergeTable(_ rawMerges: [ExactJSON], vocab: [[UInt8]: Int32]) throws -> [UInt64: Merge] {
        var merges: [UInt64: Merge] = [:]
        merges.reserveCapacity(rawMerges.count)
        for (rank, raw) in rawMerges.enumerated() {
            let pair: [[UInt8]]
            switch raw {
            case .array(let parts): pair = parts.compactMap { if case .string(let bytes) = $0 { bytes } else { nil } }
            case .string(let line): pair = line.split(separator: 0x20, omittingEmptySubsequences: false).map(Array.init)
            default: throw RuntimeFailure.assetMismatch
            }
            guard pair.count == 2, let left = vocab[pair[0]], let right = vocab[pair[1]],
                  let merged = vocab[pair[0] + pair[1]] else { throw RuntimeFailure.assetMismatch }
            merges[key(left, right)] = Merge(rank: rank, id: merged)
        }
        return merges
    }

    private static func addedTokens(_ value: Any?) throws -> [NuExtractQwenTokenizer.AddedToken] {
        try (value as? [[String: Any]] ?? []).compactMap { row in
            guard let content = row["content"] as? String, !content.isEmpty, let rawID = row["id"] as? Int else { return nil }
            guard let id = Int32(exactly: rawID), id >= 0 else { throw RuntimeFailure.assetMismatch }
            let normalized = row["normalized"] as? Bool ?? false
            let scalars = content.unicodeScalars.map { normalized && $0 == " " ? replacement : $0 }
            return NuExtractQwenTokenizer.AddedToken(token: content, scalars: scalars, id: id,
                lstrip: row["lstrip"] as? Bool ?? false, rstrip: row["rstrip"] as? Bool ?? false,
                normalized: normalized, special: row["special"] as? Bool ?? false)
        }
    }
}
