// BotLink+List.swift
//
// The `list` subcommand operation.

import Foundation

extension BotLink {
    /// Iteration cap for `list` cursor-following. tools/list pages are
    /// server-controlled; a misbehaving server that loops cursors forever
    /// must not hang the one-shot process. 64 pages × any sane page size
    /// covers every real surface by orders of magnitude.
    private static let maxListPages = 64

    /// `list`: emit the MCP tools/list RESULT OBJECT — `{"tools":[…]}`.
    /// Follows `nextCursor` internally and prints ONE combined array; the
    /// caller never loops.
    public static func list(transport: BotLinkTransport) async -> BotLinkOutcome {
        var tools: [[String: Any]] = []
        var cursor: String?
        var requestID = 2
        for _ in 0..<maxListPages {
            var params: [String: Any] = [:]
            if let cursor { params["cursor"] = cursor }
            let frame = McpOneShot.encodeFrame(id: requestID, method: "tools/list", params: params)
            let obj: [String: Any]
            do {
                guard let response = try await transport.send(frame, requestID) else {
                    return failure("no response received")
                }
                obj = response
            } catch {
                return failure("\(error)")
            }
            if let err = obj["error"] {
                return failure("tool error: \(err)")
            }
            guard let result = obj["result"] as? [String: Any] else {
                return failure("no result field in tools/list response")
            }
            tools.append(contentsOf: (result["tools"] as? [[String: Any]]) ?? [])
            cursor = result["nextCursor"] as? String
            if cursor == nil || cursor?.isEmpty == true {
                return BotLinkOutcome(stdoutJSON: ["tools": tools], exitCode: 0)
            }
            requestID += 1
        }
        return failure("tools/list did not terminate within \(maxListPages) pages")
    }
}
