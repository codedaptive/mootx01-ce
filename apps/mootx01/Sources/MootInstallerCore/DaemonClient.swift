// DaemonClient.swift
//
// Harness Memory Mode: the estate client protocol. Overview: HarnessMemoryPaths.swift.

import Foundation

/// Abstraction over the estate MCP HTTP transport.
/// The live implementation posts JSON-RPC 2.0 to `http://127.0.0.1:4242`.
/// Tests inject a mock that records calls and returns preset responses without
/// a running daemon.
public protocol DaemonClient: Sendable {
    /// File a memory with the estate. Returns true if the write was confirmed.
    /// - Parameters:
    ///   - location: location hint, e.g. `harness/<slug>/<name>` or
    ///     `harness-import/<slug>/<name>`.
    ///   - content: verbatim file body (byte-exact for restore round-trips).
    ///   - subject: one-line telegraphic assertion (≤120 chars) for recall result
    ///     lists. The estate requires it.
    ///   - eventTime: temporal anchor; for ingest this is the file mtime.
    ///   - kind: optional content kind hint (`"list"` for MEMORY.md index files).
    func fileMemory(location: String, content: String, subject: String, eventTime: Date, kind: String?) async throws -> Bool

    /// List estate memories whose location begins with `prefix`.
    /// Returns active records only, complete across every server page. The
    /// server never lists a superseded row, so `isSuperseded` is false on
    /// every record this call returns.
    func listMemories(locationPrefix: String) async throws -> [HarnessMemoryRecord]

    /// Fetch one estate record by id.
    /// Returns nil when the server reports the id unknown, which is also the
    /// answer for a superseded row (the server hides superseded rows from
    /// `moot_memory_get`). Throws on transport failure.
    func getMemory(id: String) async throws -> HarnessMemoryRecord?

    /// Quick liveness check. Returns true if the daemon responded within the
    /// client's configured timeout; false on any network or timeout error.
    func ping() async -> Bool
}
