// BotLink+Rpc.swift
//
// The `rpc` subcommand operation.

import Foundation

extension BotLink {
    /// `rpc`: the escape hatch — one caller-authored JSON-RPC frame in, one
    /// frame out. The frame string is forwarded VERBATIM (no re-encoding of
    /// caller bytes). A notification (no `id`) produces empty stdout, exit
    /// 0. A response frame is printed whole; exit maps 0 / 2 (`result.isError`)
    /// / 1 (JSON-RPC `error` member — the hop worked but the call failed at
    /// the protocol level; stdout is the frame itself, still parseable).
    public static func rpc(frame: String, transport: BotLinkTransport) async -> BotLinkOutcome {
        guard let data = frame.data(using: .utf8),
              let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            // A malformed frame is caller usage error, not a transport
            // failure: exit 64.
            return BotLinkOutcome(
                stdoutJSON: ["ok": false, "error": "rpc frame is not a JSON object"],
                exitCode: 64
            )
        }
        let expectID = obj["id"]
        do {
            guard let response = try await transport.send(frame, expectID) else {
                // Notification: no response frame, empty stdout, exit 0.
                return BotLinkOutcome(stdoutJSON: nil, exitCode: 0)
            }
            let exitCode: Int32
            if response["error"] != nil {
                exitCode = 1
            } else if let result = response["result"] as? [String: Any],
                      isErrorResult(result) {
                exitCode = 2
            } else {
                exitCode = 0
            }
            return BotLinkOutcome(stdoutJSON: response, exitCode: exitCode)
        } catch {
            return failure("\(error)")
        }
    }
}
