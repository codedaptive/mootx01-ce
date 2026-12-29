// LaneToolResult+Community.swift
//
// How moot-mgr reads the `result` of a Community contract tool on the lane. A
// Community tool's state is its whole `structuredContent`, not a `data` key
// inside it; a refusal is read as `LaneToolResult.read` reads one.

import Foundation

extension LaneToolResult {
    /// Read a Community tool's result JSON text: `.ok` with the whole
    /// `structuredContent` object (`{}` when the result has none: a write
    /// reply may carry only its envelope) and the `content` texts joined with
    /// newlines; an `isError` result as `.refused` with its filtered code. Nil
    /// when the result is not a JSON object, or is not `isError` and has a
    /// `structuredContent` that is not an object.
    static func readCommunity(_ result: Data) -> LaneToolResult? {
        guard let object = try? JSONSerialization.jsonObject(with: result) as? [String: Any] else { return nil }
        let structured = object["structuredContent"]
        if object["isError"] as? Bool == true {
            let error = (structured as? [String: Any])?["error"] as? [String: Any]
            return .refused(code: refusalCode(error?["code"] as? String))
        }
        guard let fields = (structured ?? [String: Any]()) as? [String: Any],
              let data = try? JSONSerialization.data(withJSONObject: fields)
        else { return nil }
        let items = object["content"] as? [[String: Any]] ?? []
        return .ok(data: data, reply: items.compactMap { $0["text"] as? String }.joined(separator: "\n"))
    }
}
