// HTTPReadAPISSETests.swift
//
// GET /api/events?stream=1 streams events as SSE frames over a real loopback connection.

import Testing
import Foundation
import ObserverSink
@testable import MootManager
@testable import MootManagerTestSupport

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

// MARK: - SSE live tail

/// Runs `body` and returns its outcome, so a test can stop its host and join its
/// fixture on both the success and the failure path before it asserts.
private func outcomeOf<T>(_ body: () async throws -> T) async -> Result<T, any Error> {
    do { return .success(try await body()) } catch { return .failure(error) }
}

/// True when `text` ends at the blank line of a `data:` frame that follows the
/// `text/event-stream` response head.
private func isCompleteSSEFrame(_ text: String) -> Bool {
    text.utf8.suffix(2).elementsEqual([0x0A, 0x0A]) && text.range(of: "\r\n\r\ndata: ") != nil
}

struct HTTPReadAPISSETests {

    @Test("GET /api/events?stream=1 streams events as SSE frames")
    func sseLiveTail() async throws {
        let (host, port) = try await httpReadAPIMakeStartedHost()
        // The read runs its blocking socket work on the reader's dedicated queue. The
        // host stops before any assertion, even if seeding or reading fails.
        let outcome = await outcomeOf {
            let store = try await host.managerHandle().statsStore()
            // Seed one event so the first poll has something to emit.
            try await store.insertEvent(kind: "capture", nounType: 7, rowID: UUID().uuidString,
                                        estate: "e-sse", ts: 100, dropboxID: "d")
            return try await readSSEFrame(port: port)
        }
        await host.stop()
        let frame = try outcome.get()

        // The context is probed inside the worker, so this is where the socket work ran.
        #expect(frame.executionContext == .dispatchWorker)
        #expect(frame.text.contains("text/event-stream"))
        #expect(frame.text.contains("data:"))
        // The seeded event's nounType=7 appears in the streamed JSON.
        #expect(frame.text.contains("\"nounType\":7"))
        // The read ends at the frame's blank line, not at the first `data:` substring.
        #expect(isCompleteSSEFrame(frame.text))
    }

}
