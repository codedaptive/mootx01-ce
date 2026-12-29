// BotLinkCommand.swift
//
// `mootx01 botlink` — the explicit AI data path for cloud agents.
// Also reachable as the `mootx01-botLink` argv0 symlink (ArgvDispatch
// prepends `botlink`). Thin ArgumentParser wrapper around the testable
// engine in MootInstallerCore/BotLink.swift, per this app's established
// split (see ArgvDispatch.swift's header).
//
// Transport select copies `query`, not `proxy`: 250 ms TCP probe of the
// resolved loopback port → POST one stateless JSON-RPC frame (no
// initialize, no Origin header, no session id); daemon down or `--db`
// pinned → spawn a `mootx01 serve` subprocess via the shared McpOneShot
// seam and exit when the one response arrives. No daemon is left behind,
// no session file is written.
//
// SECURITY BOUNDARY: `--http` accepts loopback URLs ONLY
// (http://127.0.0.1:*, http://localhost:*, http://[::1]:*), and only at
// the JSON-RPC root path — no deeper route, no query, no fragment. A
// rejected URL exits 64 before any URLRequest is constructed — the estate
// never leaves the Mac; botLink is a local hop, not a server. The
// root-path rule keeps this transport off the daemon's
// control plane, which shares the same loopback listener and grants
// sensitivity tiers to whoever POSTs a fresh timestamp.

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore

/// `mootx01 botlink` — one-shot MCP transport for cloud agents.
struct BotLinkCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "botlink",
        abstract: "One-shot MCP transport for cloud agents (machine JSON stdout, loopback only).",
        discussion: """
        The explicit AI data path for a cloud agent whose only channel to
        this Mac is a permissioned one-shot shell. One invocation performs
        one MCP operation against the local estate and exits. stdout is
        exactly one JSON value — no banners, no log lines; diagnostics go
        to stderr. Exit codes: 0 success, 2 tool error (isError true),
        1 transport failure, 64 usage / non-loopback --http.
        The estate never leaves this Mac: botLink talks to the loopback
        daemon or spawns a local serve subprocess, nothing else.
        """,
        subcommands: [Ping.self, List.self, Call.self, Rpc.self]
    )

    /// `botlink ping` — liveness + identity with transport attribution.
    struct Ping: AsyncParsableCommand {
        static let configuration = CommandConfiguration(
            commandName: "ping",
            abstract: "Liveness + identity: moot_estate_ping plus transport attribution."
        )

        @OptionGroup var options: BotLinkOptions

        func run() async throws {
            let transport = try BotLinkWiring.transport(options: options)
            try BotLinkWiring.emit(await BotLink.ping(transport: transport))
        }
    }

    /// `botlink list` — the combined MCP tools/list result object.
    struct List: AsyncParsableCommand {
        static let configuration = CommandConfiguration(
            commandName: "list",
            abstract: "Emit the MCP tools/list result object; cursors are followed internally."
        )

        @OptionGroup var options: BotLinkOptions

        func run() async throws {
            let transport = try BotLinkWiring.transport(options: options)
            try BotLinkWiring.emit(await BotLink.list(transport: transport))
        }
    }

    /// `botlink call <verb>` — one tools/call, raw result object out.
    struct Call: AsyncParsableCommand {
        static let configuration = CommandConfiguration(
            commandName: "call",
            abstract: "Issue one ARIA tool call; stdout is the raw MCP result object."
        )

        @OptionGroup var options: BotLinkOptions

        @Argument(help: "ARIA verb name without moot_ prefix, e.g. 'memory_search'.")
        var verb: String

        @Option(name: .long, help: "Tool arguments as a JSON object (nested objects/arrays supported).")
        var args: String?

        @Argument(parsing: .allUnrecognized,
                  help: "Additional tool arguments as --key value pairs (overlay onto --args).")
        var remaining: [String] = []

        func run() async throws {
            // --args is the base, --key pairs overlay (KV wins on collision).
            var base: [String: Any] = [:]
            if let args {
                guard let parsed = BotLink.parseArgsJSON(args) else {
                    try BotLinkWiring.emit(BotLinkOutcome(
                        stdoutJSON: ["ok": false, "error": "--args must be a JSON object"],
                        exitCode: 64
                    ))
                    return
                }
                base = parsed
            }
            let merged = BotLink.overlayArguments(
                base: base,
                overlay: BotLink.parseKVArguments(remaining)
            )
            let transport = try BotLinkWiring.transport(options: options)
            try BotLinkWiring.emit(
                await BotLink.call(verb: verb, arguments: merged, transport: transport))
        }
    }
}
