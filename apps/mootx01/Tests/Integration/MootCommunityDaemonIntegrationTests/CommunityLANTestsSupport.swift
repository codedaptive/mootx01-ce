// CommunityLANTestsSupport.swift
//
// The scratch layout and ledger, the coordinator scope, the accept, stop and bounded
// waits, and the JSON field readers shared by the CommunityLANTests files. The HTTP
// client is httpGET.swift.

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP
import ServingLib

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

// MARK: - Test infrastructure

/// Per-test scratch directory with a pre-populated capture ledger.
///
/// The ledger is the format `CommunityCaptureCoordinator` writes:
///   { "<requestID>": { "recordID": "...", "destinationID": "...", "sensitivity": "...",
///                      "exportEligible": <bool>, "lanEligible": <bool> } }
///
/// We write it directly here rather than going through the capture coordinator to
/// avoid needing a real estate (the LAN coordinator reads only the ledger file).
struct LANScratch {
    let layoutURL: URL

    init() throws {
        layoutURL = FileManager.default.temporaryDirectory
            .appendingPathComponent("d2-lan-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(
            at: layoutURL, withIntermediateDirectories: true,
            attributes: [.posixPermissions: 0o700]
        )
    }

    func remove() { try? FileManager.default.removeItem(at: layoutURL) }

    var ledgerURL: URL { layoutURL.appendingPathComponent("capture-ledger.json") }

    /// Write a ledger with the specified entries.
    ///
    /// Each tuple: (requestIDSuffix, recordID, sensitivity, exportEligible, lanEligible).
    func writeLedger(_ entries: [(String, String, String, Bool, Bool)]) throws {
        var dict: [String: [String: Any]] = [:]
        for (suffix, recordID, sensitivity, export, lanE) in entries {
            dict["req-\(suffix)"] = [
                "recordID": recordID,
                "destinationID": "personal/capture",
                "sensitivity": sensitivity,
                "exportEligible": export,
                "lanEligible": lanE,
            ]
        }
        let data = try JSONSerialization.data(withJSONObject: dict)
        try data.write(to: ledgerURL)
    }

    /// Make a test coordinator bound to 127.0.0.1:0 (sandbox-safe).
    func makeCoordinator(hasAuthority: Bool = true) -> CommunityLANCoordinator {
        CommunityLANCoordinator(layoutURL: layoutURL, hasAuthority: hasAuthority)
    }
}

/// Joins listener shutdown before the test leaves, including early returns and HTTP errors.
func withLANCoordinator(
    _ coord: CommunityLANCoordinator,
    _ body: () async throws -> Void
) async throws {
    do {
        try await body()
    } catch {
        _ = await coord.stop()
        throw error
    }
    _ = await coord.stop()
}

/// Waits for the accept-loop announcement; the deadline only bounds a missing signal.
func awaitAccepting(_ stream: AsyncStream<Void>) async throws {
    let announced = await withTaskGroup(of: Bool.self) { group in
        group.addTask {
            var iterator = stream.makeAsyncIterator()
            return await iterator.next() != nil
        }
        group.addTask {
            try? await Task.sleep(for: .seconds(5))
            return false
        }
        let first = await group.next() ?? false
        group.cancelAll()
        return first
    }
    try #require(announced, "LAN listener did not announce accepting within 5 seconds; HTTP requests cannot start")
}

/// Waits until `status()` reports stopped. The coordinator has no stop-entered signal,
/// so this reads its state between yields; the deadline only bounds a stop that never runs.
func awaitStatusStopped(_ coord: CommunityLANCoordinator) async throws {
    let deadline = ContinuousClock.now + .seconds(5)
    while discriminator(await coord.status()) != "stopped" {
        try #require(ContinuousClock.now < deadline, "stop() did not publish stopped within 5 seconds")
        await Task.yield()
    }
}

/// Awaits `task`'s value, or returns nil when it has not finished within 5 seconds.
/// A task that never finishes is left running, so the test records an Issue
/// instead of hanging; the final stop() in `withLANCoordinator` then unblocks it.
func awaitBounded<T: Sendable>(_ task: Task<T, Never>) async -> T? {
    let outcome = AsyncStream<T?>.makeStream()
    Task { outcome.continuation.yield(await task.value) }
    let timer = Task {
        try? await Task.sleep(for: .seconds(5))
        outcome.continuation.yield(nil)
    }
    defer {
        timer.cancel()
        outcome.continuation.finish()
    }
    var iterator = outcome.stream.makeAsyncIterator()
    return await iterator.next() ?? nil
}

/// Extract the discriminating field from a JSONValue response.
func discriminator(_ v: JSONValue) -> String? {
    if case .object(let fields) = v {
        if case .string(let s) = fields["state"] { return s }
        if case .string(let s) = fields["outcome"] { return s }
    }
    return nil
}

/// Extract a String field from a JSONValue object.
func stringField(_ v: JSONValue, _ key: String) -> String? {
    if case .object(let fields) = v, case .string(let s) = fields[key] { return s }
    return nil
}

/// Extract an Int field from a JSONValue object (accepts integer or double).
func intField(_ v: JSONValue, _ key: String) -> Int? {
    if case .object(let fields) = v {
        if case .integer(let i) = fields[key] { return Int(i) }
        if case .double(let d) = fields[key] { return Int(d) }
    }
    return nil
}
