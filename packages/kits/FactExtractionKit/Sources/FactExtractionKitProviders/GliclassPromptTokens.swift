import Foundation
import ModelRuntimeKit

public struct GliclassPromptTokens: Sendable, Equatable {
    public let open: Int32, close: Int32, label: Int32, separator: Int32, pad: Int32
    public let openToken: String, closeToken: String

    public var reservedMarkers: [String] {
        [openToken, closeToken].reduce(GliclassPrompt.reservedMarkers) { $0.contains($1) ? $0 : $0 + [$1] }
    }

    init(tokenizerJSON root: [String: Any]) throws {
        var added: [String: Int32] = [:]
        for row in root["added_tokens"] as? [[String: Any]] ?? [] {
            guard let content = row["content"] as? String,
                  let id = (row["id"] as? Int).flatMap({ Int32(exactly: $0) }) else { continue }
            added[content] = added[content] ?? id
        }
        let pads = ["[PAD]", "<pad>"].compactMap { added[$0] }
        guard let label = added["<<LABEL>>"], let separator = added["<<SEP>>"], pads.count == 1 else {
            throw RuntimeFailure.assetMismatch
        }
        let (openToken, closeToken, specials) = try Self.singleTemplate(root["post_processor"])
        self.open = try Self.specialID(openToken, in: specials)
        self.close = try Self.specialID(closeToken, in: specials)
        self.label = label
        self.separator = separator
        self.pad = pads[0]
        self.openToken = openToken
        self.closeToken = closeToken
    }

    private static func singleTemplate(_ value: Any?) throws -> (String, String, [String: Any]) {
        guard let post = value as? [String: Any], post["type"] as? String == "TemplateProcessing",
              let single = post["single"] as? [[String: Any]], single.count == 3,
              let open = (single[0]["SpecialToken"] as? [String: Any])?["id"] as? String,
              single[1]["Sequence"] is [String: Any],
              let close = (single[2]["SpecialToken"] as? [String: Any])?["id"] as? String,
              let specials = post["special_tokens"] as? [String: Any] else {
            throw RuntimeFailure.assetMismatch
        }
        return (open, close, specials)
    }

    private static func specialID(_ token: String, in specials: [String: Any]) throws -> Int32 {
        guard let ids = (specials[token] as? [String: Any])?["ids"] as? [Int], ids.count == 1,
              let id = Int32(exactly: ids[0]) else {
            throw RuntimeFailure.assetMismatch
        }
        return id
    }
}
