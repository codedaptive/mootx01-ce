// InFlightCountTests.swift
//
// The in-flight COUNT probes must agree with the in-flight LISTING for a queue
// holding several streams and several statuses, because depth probes polled in
// a loop (the reindex backfill's backpressure wait) rely on the count to avoid
// decoding every in-flight row.
//
// Success criteria:
//   1. `inFlightCount()` equals `inFlight().count`;
//   2. `inFlightCount(stream:)` equals the listing filtered to that stream;
//   3. "new" and "done" jobs are never counted;
//   4. an unknown stream counts zero;
//   5. the QueueKit facade routes to the backend counts.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
@testable import QueueKit
import QueueKitSharedTestSupport

private let streamA = StreamID(rawValue: "encode")
private let streamB = StreamID(rawValue: "import")

@Suite("QueueBackend in-flight count")
struct InFlightCountTests {

    private func mixedQueue() async throws -> PersistenceKitBackend {
        let backend = try await makeInMemoryPersistenceKitBackend()
        var seq = 0
        func next() -> Int { seq += 1; return seq }
        for _ in 0..<4 { try await backend.write(numberedJob(next(), stream: streamA)) }
        for _ in 0..<2 { try await backend.write(numberedJob(next(), stream: streamB)) }
        let claimed = try await backend.drainAvailable(limit: 100_000)
        let firstA = claimed.first { $0.job.streamID == streamA }!
        try await backend.complete(firstA.job.id, status: .done, artifacts: [])
        for _ in 0..<2 { try await backend.write(numberedJob(next(), stream: streamA)) }
        try await backend.write(numberedJob(next(), stream: streamB))
        return backend
    }

    @Test("counts equal the listing for a mixed-status, mixed-stream queue")
    func countsMatchListing() async throws {
        let backend = try await mixedQueue()
        let listed = try await backend.inFlight()
        #expect(listed.count == 5)
        #expect(try await backend.inFlightCount() == listed.count)
        for stream in [streamA, streamB] {
            let expected = listed.filter { $0.streamID == stream }.count
            #expect(try await backend.inFlightCount(stream: stream) == expected)
        }
        #expect(try await backend.inFlightCount(stream: streamA) == 3)
        #expect(try await backend.inFlightCount(stream: streamB) == 2)
    }

    @Test("an unknown stream counts zero")
    func unknownStreamIsZero() async throws {
        let backend = try await mixedQueue()
        #expect(try await backend.inFlightCount(
            stream: StreamID(rawValue: "dreaming")) == 0)
    }

    @Test("the facade routes to the backend counts")
    func facadeRoutes() async throws {
        let backend = try await mixedQueue()
        let kit = QueueKit(backend: backend)
        #expect(try await kit.inFlightCount() == 5)
        #expect(try await kit.inFlightCount(stream: streamA) == 3)
    }
}
