// McpOneShot.swift
//
// One-shot MCP-over-stdio subprocess machinery. Spawns a
// short-lived `mootx01 serve` subprocess, performs the MCP handshake
// (initialize → initialized notification → the one caller-supplied
// frame), reads the matching response, closes stdin so the subprocess
// exits, and returns the parsed response object.
//
// Lives in MootInstallerCore (not the `mootx01` executable target) per
// this app's established split: MootInstallerCore holds testable logic;
// the executable target is a thin CLI wrapper. Both `mootx01 query` and
// `mootx01 botlink` call through this single seam — one implementation,
// two command-layer wrappers, no parallel subprocess paths.
//
// Wire shape: `initialize`, the `initialized` notification, then the call.
// The server treats `initialized` as a no-op notification.
//
// McpOneShotError, McpLoopback and ProcessTerminationWaiter each have a file of
// their own; McpOneShot's members are split across McpOneShot+*.swift.

import Foundation
import ServingLib

/// One-shot JSON-RPC-over-stdio MCP calls against a spawned subprocess.
public enum McpOneShot {

    /// Encode one newline-free JSON-RPC 2.0 frame.
    ///
    /// - Parameters:
    ///   - id: the request id; `nil` produces a notification (no `id` key).
    ///   - method: the JSON-RPC method (e.g. `"tools/call"`, `"tools/list"`).
    ///   - params: the params object.
    public static func encodeFrame(id: Int?, method: String, params: [String: Any]) -> String {
        guard let encoded = try? JSONRPCRequest(
            id: id.map { .integer(Int64($0)) }, method: method, params: JSONValue.from(params)
        ).encoded() else { return "" }
        return String(decoding: encoded, as: UTF8.self)
    }

    /// Spawn `binaryPath serveArgs...`, handshake, send `frame`, and return
    /// the response object whose `id` equals `expectID`.
    ///
    /// - Parameters:
    ///   - binaryPath: absolute path of the binary to spawn. Command layers
    ///     resolve this via `Bundle.main.executableURL` (argv[0] is
    ///     caller-controlled and untrusted); tests point it at a stub script.
    ///   - serveArgs: subprocess arguments (typically `["serve"]` or
    ///     `["serve", "--db", name]`).
    ///   - frame: the one JSON-RPC frame to send after the handshake.
    ///   - expectID: the request frame's id. Matched against response `id`
    ///     via Foundation object equality, so `Int` and `String` ids both
    ///     work (the `rpc` escape hatch forwards caller-authored ids
    ///     verbatim). Pass `nil` for a notification frame: no response is
    ///     awaited and the return value is `nil`.
    ///   - clientName: the MCP `clientInfo.name` sent in `initialize`
    ///     (`"mootx01-query"` / `"mootx01-botlink"` — attribution only).
    /// - Returns: the parsed response object, or `nil` when `expectID` is
    ///   `nil` (notification — one frame in, zero frames out).
    /// - Throws: `McpOneShotError.noResponse` when a response was expected
    ///   and no frame with a matching id arrived before stdout EOF;
    ///   `McpOneShotError.writeFailed` when a frame cannot be written (the
    ///   subprocess exited or closed its stdin);
    ///   `Process.run` errors propagate unchanged.
    public static func subprocessCall(
        binaryPath: String,
        serveArgs: [String],
        frame: String,
        expectID: Any?,
        clientName: String
    ) async throws -> [String: Any]? {
        try await subprocessCall(
            binaryPath: binaryPath, serveArgs: serveArgs, frame: frame,
            expectID: expectID, clientName: clientName, settle: .production)
    }
}
