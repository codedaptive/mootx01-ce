// BotLink+Internals.swift
//
// The result and failure shaping the subcommand operations share.

import Foundation

extension BotLink {
    /// A tools/call result is an error when `isError` is true. Absent or
    /// false both mean success (normative table: "isError false or absent").
    static func isErrorResult(_ result: [String: Any]) -> Bool {
        (result["isError"] as? Bool) == true
    }

    /// Shape a transport/daemon/parse failure: `{"ok":false,"error":…}`,
    /// exit 1.
    static func failure(_ message: String) -> BotLinkOutcome {
        BotLinkOutcome(stdoutJSON: ["ok": false, "error": message], exitCode: 1)
    }

    /// Send one frame and hand the response object to `handle`. All thrown
    /// transport errors and protocol-level `error` members collapse to the
    /// shaped exit-1 failure; a missing response does too.
    static func withResponse(
        _ transport: BotLinkTransport,
        _ frame: String,
        expectID: Int,
        handle: ([String: Any]) -> BotLinkOutcome
    ) async -> BotLinkOutcome {
        do {
            guard let obj = try await transport.send(frame, expectID) else {
                return failure("no response received")
            }
            if let err = obj["error"] {
                return failure("tool error: \(err)")
            }
            return handle(obj)
        } catch {
            return failure("\(error)")
        }
    }
}
