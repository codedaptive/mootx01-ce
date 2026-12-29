// BotLink+Ping.swift
//
// The `ping` subcommand operation.

import Foundation

extension BotLink {
    /// `ping`: liveness + identity. One `tools/call moot_estate_ping` plus
    /// transport attribution. Success stdout is the shaped object
    /// (`ok`/`transport`/`endpoint`/`estate`/`estateId`/`build`); fields
    /// the payload cannot fill are omitted. `toolCount` is omitted because
    /// the ping payload does not carry it (never invent values).
    public static func ping(transport: BotLinkTransport) async -> BotLinkOutcome {
        let frame = McpOneShot.encodeFrame(id: 2, method: "tools/call", params: [
            "name": "moot_estate_ping",
            "arguments": [:] as [String: Any]
        ])
        return await withResponse(transport, frame, expectID: 2) { obj in
            guard let result = obj["result"] as? [String: Any] else {
                return failure("no result field in ping response")
            }
            if isErrorResult(result) {
                // DELIBERATE CHOICE (normative): estate_ping
                // has reachable isError paths (quiesced/draining estate,
                // unmounted estate). Exit 2 is load-bearing — a failed tool
                // must be distinguishable from a dead hop — and stdout is
                // the RAW result object (parseable, carries the server's own
                // error content), NOT the synthesized `{"ok":true,…}` shape
                // (which only describes a live estate) and NOT
                // `{"ok":false,…}` (which is reserved for transport
                // failures, exit 1). Do not "fix" this into either shape.
                return BotLinkOutcome(stdoutJSON: result, exitCode: 2)
            }
            var payload: [String: Any] = [
                "ok": true,
                "transport": transport.kind,
            ]
            if let endpoint = transport.endpoint { payload["endpoint"] = endpoint }
            if let content = result["content"] as? [[String: Any]],
               let text = content.first?["text"] as? String {
                let parsed = parsePong(text)
                if let estate = parsed.estate { payload["estate"] = estate }
                if let estateId = parsed.estateId { payload["estateId"] = estateId }
                if let build = parsed.build { payload["build"] = build }
                // Advisory lines (version_skew / update_available) are
                // diagnostics: they go to stderr, keeping stdout machine
                // JSON only (non-negotiable 5). Not an `advisories` field —
                // the normative ping shape has no such field and botLink
                // never invents values.
                for advisory in parsed.advisories {
                    FileHandle.standardError.write(Data("mootx01 botlink: \(advisory)\n".utf8))
                }
            }
            return BotLinkOutcome(stdoutJSON: payload, exitCode: 0)
        }
    }
}
