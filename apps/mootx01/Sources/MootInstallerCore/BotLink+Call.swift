// BotLink+Call.swift
//
// The `call` subcommand operation.

import Foundation

extension BotLink {
    /// `call`: one `tools/call moot_<verb>`. Stdout is the RAW MCP result
    /// object (with `content` and `isError`) — never unwrapped, never
    /// prettified into prose. Exit 0/2 by `isError`.
    public static func call(
        verb: String,
        arguments: [String: Any],
        transport: BotLinkTransport
    ) async -> BotLinkOutcome {
        // Same mapping as query: the caller passes the ARIA verb without
        // the moot_ prefix; botLink prepends it.
        let frame = McpOneShot.encodeFrame(id: 2, method: "tools/call", params: [
            "name": "moot_\(verb)",
            "arguments": arguments
        ])
        return await withResponse(transport, frame, expectID: 2) { obj in
            guard let result = obj["result"] as? [String: Any] else {
                return failure("no result field in tools/call response")
            }
            return BotLinkOutcome(
                stdoutJSON: result,
                exitCode: isErrorResult(result) ? 2 : 0
            )
        }
    }
}
