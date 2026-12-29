// BotLinkCommandTestsSupport.swift
//
// MootInstallerCoreTests: the payload builders shared by the botLink
// transport-engine suites (BotLinkPingTests, BotLinkListTests,
// BotLinkCallTests, BotLinkRpcTests).
//
// The botLink suites test the one-shot MCP transport engine.
//
// The testable engine lives in MootInstallerCore (BotLink.swift +
// McpOneShot.swift) per this app's established split: MootInstallerCore
// holds testable logic; the `mootx01` executable target is a thin CLI
// wrapper that tests cannot import. `BotLinkWiring.swift` (executable
// target) wires real transports around the engine tested here.
//
// Transport stubbing is closure injection (the ReleaseDownloader mockFetch
// precedent) — no live HTTP server. The subprocess path is stubbed with a
// fake `serve` shell script that speaks canned newline-delimited JSON-RPC.

import Foundation
import Testing

@testable import MootInstallerCore

/// A tools/call result payload with a single text content item.
func textResult(_ text: String, isError: Bool = false) -> [String: Any] {
    [
        "content": [["type": "text", "text": text]],
        "isError": isError,
    ]
}

func response(id: Any, result: [String: Any]) -> [String: Any] {
    ["jsonrpc": "2.0", "id": id, "result": result]
}

/// Assert the outcome's stdout serializes as strict JSON and hand back the
/// re-parsed object for shape assertions. Every botLink stdout path must
/// survive this round-trip — the machine-JSON contract.
func strictJSON(_ outcome: BotLinkOutcome) throws -> Any {
    let serialized = BotLink.serializeStdout(try #require(outcome.stdoutJSON))
    let data = try #require(serialized.data(using: .utf8))
    return try JSONSerialization.jsonObject(with: data)
}
