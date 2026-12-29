// LaneToolResult.swift
//
// How moot-mgr reads the `result` of a lane `tools/call`: the tool's data and
// verbatim reply, or a refusal reduced to its code. A refusal's message is never
// kept, so it cannot reach a route's answer.

import Foundation

/// A `tools/call` result as the gated feature routes use it.
enum LaneToolResult: Equatable, Sendable {
    /// `structuredContent.data` (a JSON object, as JSON text; `{}` when the
    /// result has no `data` key; for `readCommunity`, the whole
    /// `structuredContent`) and the text of the result's `content` items,
    /// joined with newlines ("" when there is none).
    case ok(data: Data, reply: String)
    /// An `isError` result. `code` is `structuredContent.error.code` when it is 1
    /// to 64 characters of `a`-`z`, `0`-`9` and `_`; `unknown` otherwise.
    case refused(code: String)

    /// Read a `tools/call` result's JSON text. Nil when it is not a JSON object,
    /// or when it is not `isError` and has a `structuredContent.data` that is not
    /// an object. A successful result with no `data` reads as `{}`: an R-370
    /// write reply may carry only its envelope.
    static func read(_ result: Data) -> LaneToolResult? {
        guard let object = try? JSONSerialization.jsonObject(with: result) as? [String: Any] else { return nil }
        let structured = object["structuredContent"] as? [String: Any]
        if object["isError"] as? Bool == true {
            let error = structured?["error"] as? [String: Any]
            return .refused(code: refusalCode(error?["code"] as? String))
        }
        guard let fields = (structured?["data"] ?? [String: Any]()) as? [String: Any],
              let data = try? JSONSerialization.data(withJSONObject: fields)
        else { return nil }
        let items = object["content"] as? [[String: Any]] ?? []
        return .ok(data: data, reply: items.compactMap { $0["text"] as? String }.joined(separator: "\n"))
    }

    /// `code` when it has the shape of a refusal code; `unknown` otherwise.
    static func refusalCode(_ code: String?) -> String {
        guard let code, (1...64).contains(code.utf8.count),
              code.utf8.allSatisfy({ (0x61...0x7A).contains($0) || (0x30...0x39).contains($0) || $0 == 0x5F })
        else { return "unknown" }
        return code
    }
}
