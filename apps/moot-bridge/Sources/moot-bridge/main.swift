import Foundation

// main.swift — moot-bridge CLI entry point.
//
// Hand-rolled argument parsing — no swift-argument-parser dependency, so the
// Swift package adds no third-party dependency of its own.
//
//   moot-bridge --config <c.json> [--stats-store <stats.sqlite>] [--report-interval N]
//
// The AI client launches `moot-bridge --config c.json` as its memory MCP server.
// The bridge:
//   - handshakes BOTH configured backends at startup (initialize),
//   - serves the client over stdin/stdout (one JSON-RPC object per line),
//   - mirrors each write the primary's verbMap names to the other backend after
//     the primary replies; serves every READ from the primary,
//   - lets the AI flip the primary mid-session via the bridge_set_primary tool,
//   - tracks per-backend latency series and the secondary-failure count, flushed
//     periodically to the ObserverSink stats store (--stats-store) and to stderr.
//
// stdout is the client's JSON-RPC channel — NOTHING but JSON-RPC responses ever
// goes there. All logs, stats, and diagnostics go to stderr.

// MARK: - main

let args = Array(CommandLine.arguments.dropFirst())
if args.isEmpty || args.contains("--help") || args.contains("-h") {
    FileHandle.standardError.write(Data(usageText().utf8))
    exit(args.isEmpty ? 1 : 0)
}

do {
    try await runBridge(args)
} catch {
    // All errors go to stderr — stdout is reserved for the JSON-RPC channel.
    FileHandle.standardError.write(Data("moot-bridge error: \(error)\n".utf8))
    exit(1)
}
