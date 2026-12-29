// QueryCommand.swift
//
// Issue a single JSON-RPC tools/call to the ARIA MCP server and print the
// result.
//
// Transport selection:
//
//   1. Resident HTTP daemon — when no `--db` override is given and the resident
//      daemon is alive (TCP probe on the resolved port), POST the tools/call
//      frame directly. The HTTP endpoint is stateless: one POST, one response.
//      This preserves the single-writer guarantee — we never open a second
//      writer (serve subprocess) while the resident daemon holds the DB.
//
//   2. stdio subprocess — when no daemon is running, or `--db` is given (the
//      named estate is always served via subprocess regardless of what the
//      daemon serves). Spawns a short-lived
//      `mootx01 serve`, performs the MCP handshake (initialize → initialized →
//      tools/call), reads the response, then terminates the subprocess.
//
// Tool name mapping: the user passes the ARIA verb without the `moot_` prefix
// (e.g. `memory_search`) and this command prepends it.
//
// Tool arguments are `--key value` pairs, with or without a `--` separator
// before them: `query reindex --lanes dense` and
// `query reindex -- --lanes dense` make the same call. Before a `--`, `--db`
// and `--json` are this command's own options wherever they appear; after
// it, every token is a tool argument. Each value is decoded as JSON when it
// parses (numbers, booleans, arrays, objects, quoted strings) and kept as a
// string otherwise. The argv-to-tool-call mapping is pinned by
// `Tests/Fixtures/query_tool_arguments.json`.

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore
import MootEstateOpen

struct QueryCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "query",
        abstract: "Issue a single ARIA tool call (resident HTTP when available, stdio subprocess otherwise).",
        discussion: """
        If you are a cloud agent that cannot reach `127.0.0.1` on the user's
        machine and MCP `moot_*` tools are absent, use `mootx01-botLink` on the
        user's computer. Do not use `mootx01 query`. Do not open a remote MCP
        URL. If `moot_*` MCP tools exist (Cursor on the Mac), use those and
        stop.
        """
    )

    @Argument(help: "ARIA verb name without moot_ prefix, e.g. 'drawer_recall'.")
    var verb: String

    @Option(name: .long, help: "Estate to query: a registered name, or <dir>/<name> for a transient estate (forces the subprocess path). Default: the active estate.")
    var db: String?

    @Flag(name: .long, help: "Output raw JSON instead of human-readable text.")
    var json: Bool = false

    // `.allUnrecognized` collects every token the declared options do not
    // claim, `--key` options included, in argv order; after a `--`
    // terminator ArgumentParser claims nothing, so `--db` / `--json` there
    // are tool arguments. (`.remaining` would reject any `--key` before a
    // `--` as an unknown option.)
    @Argument(parsing: .allUnrecognized, help: "Tool arguments as --key value pairs.")
    var remaining: [String] = []

    /// Reject tool arguments that are not `--key value` pairs before any
    /// transport is chosen, with the usage line.
    func validate() throws {
        _ = try Self.toolArguments(Self.toolArgumentTokens(remaining))
    }

    /// The tool-argument tokens of `remaining`: ArgumentParser keeps the `--`
    /// terminator in an `.allUnrecognized` array, and the separator is not an
    /// argument, so its first occurrence is dropped. A second `--` stays and is
    /// refused by `toolArguments` unless it leads.
    static func toolArgumentTokens(_ remaining: [String]) -> [String] {
        guard let separator = remaining.firstIndex(of: "--") else { return remaining }
        var tokens = remaining
        tokens.remove(at: separator)
        return tokens
    }

    func run() async throws {
        // `--db` is resolved by the catalog here, so a bad value fails in this
        // process with the catalog's message instead of inside the serve child.
        // The value itself is passed to serve unchanged; serve resolves it the
        // same way.
        if let db {
            do { _ = try EstateOpen.catalog(selecting: db) } catch {
                let text = "mootx01 query: \(error)\n"
                Mootx01Output.standardError(text) { fputs(text, stderr); return true }
                throw ExitCode.failure
            }
        }

        let arguments = try Self.toolArguments(Self.toolArgumentTokens(remaining))
        let toolsCall = Self.toolsCallFrame(verb: verb, arguments: arguments)

        // Transport select: live daemon (HTTP, stateless per frame) unless --db
        // pins a specific estate.
        let resolvedPort = MootPaths.resolvedResidentPort(dataDir: EstateCatalog.configurationDirectory)
        if db == nil && daemonAlive(port: resolvedPort) {
            // Resident daemon is up: POST the tools/call frame directly.
            // No second writer opened — the daemon already holds the DB.
            let result = try await postToDaemon(toolsCall, port: resolvedPort)
            try render(result)
        } else {
            // No resident daemon (daemon down or --db pins a specific estate the
            // resident doesn't serve). Spawn a short-lived stdio subprocess.
            let result = try await subprocessCall(frame: toolsCall)
            try render(result)
        }
    }
}
