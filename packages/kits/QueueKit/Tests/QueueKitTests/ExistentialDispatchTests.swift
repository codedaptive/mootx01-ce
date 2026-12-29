// ExistentialDispatchTests.swift
//
// The QueueKit facade holds its backend as `any QueueBackend`. Every
// QueueBackend method that has a default body in a protocol extension
// (`writeBatch`, `completeBatch`, `pendingCount(stream:)`, `inFlightCount()`,
// `inFlightCount(stream:)`, `outstandingCount()`, `outstandingCount(stream:)`,
// `purgeCompleted(stream:submittedBefore:limit:)`, `newestSubmittedAt(stream:)`)
// is ALSO declared as a
// protocol requirement, so a call through the existential dispatches to the
// concrete backend's override.
//
// If one of those were moved to extension-only, a call through
// `any QueueBackend` would statically bind to the extension default and
// silently skip the backend's override: FilesystemBackend would lose its
// single-fsync batch write, PersistenceKitBackend its one-query counts.
// This suite pins the dispatch with a spy that records which bodies ran.
//
// Swift only, an exception to twin-test parity (R-14): Rust has no existential
// dispatch to a default body, so these cases have no Rust twin.

import Testing
import Foundation
import SubstrateTypes
@testable import QueueKit

/// Records the name of every method that runs on it. Required methods record
/// too, so a test can see an extension default reaching them instead of the
/// override.
private final class DispatchSpyBackend: QueueBackend, @unchecked Sendable {
    // Guards `log`; the spy is shared across awaits.
    private let lock = NSLock()
    private var log: [String] = []

    var calls: [String] { lock.withLock { log } }

    private func record(_ name: String) { lock.withLock { log.append(name) } }

    func write(_ job: Job) async throws { record("write") }
    func writeBatch(_ jobs: [Job]) async throws -> Int { record("writeBatch"); return jobs.count }
    func drainAvailable(limit: Int) async throws -> [(job: Job, sessionID: SessionID)] {
        record("drainAvailable"); return []
    }
    func drainAvailable(stream: StreamID, limit: Int) async throws -> [(job: Job, sessionID: SessionID)] {
        record("drainAvailable(stream:)"); return []
    }
    func pendingCount() async throws -> Int { record("pendingCount"); return 0 }
    func pendingCount(stream: StreamID) async throws -> Int { record("pendingCount(stream:)"); return 0 }
    func watch(handler: @escaping @Sendable (Job, SessionID) async throws -> Void) async throws {
        record("watch")
    }
    func complete(_ jobID: JobID, status: ObservationStatus, artifacts: [ArtifactRef]) async throws {
        record("complete")
    }
    func completeBatch(_ completions: [(jobID: JobID, status: ObservationStatus)]) async throws -> Int {
        record("completeBatch"); return completions.count
    }
    func inFlight() async throws -> [Job] { record("inFlight"); return [] }
    func inFlightCount() async throws -> Int { record("inFlightCount"); return 0 }
    func inFlightCount(stream: StreamID) async throws -> Int { record("inFlightCount(stream:)"); return 0 }
    func outstandingCount() async throws -> Int { record("outstandingCount"); return 0 }
    func outstandingCount(stream: StreamID) async throws -> Int {
        record("outstandingCount(stream:)"); return 0
    }
    func completed(streamID: StreamID?) async throws -> [Job] { record("completed"); return [] }
    func purgeCompleted(stream: StreamID, submittedBefore cutoff: Date, limit: Int) async throws -> Int {
        record("purgeCompleted"); return 0
    }
    func newestSubmittedAt(stream: StreamID) async throws -> HLC? {
        record("newestSubmittedAt(stream:)"); return nil
    }
    func release(_ jobID: JobID, session: SessionID) async throws { record("release") }
}

@Suite("QueueBackend defaulted methods dispatch to the override through any QueueBackend")
struct ExistentialDispatchTests {

    @Test("send(batch:) reaches the backend's writeBatch override")
    func batchWriteReachesOverride() async throws {
        let spy = DispatchSpyBackend()
        let kit = QueueKit(backend: spy)
        // Empty batch: the extension default would run zero `write`s and record
        // nothing, so only the override can put `writeBatch` in the log.
        _ = try await kit.send(batch: [])
        #expect(spy.calls == ["writeBatch"])
    }

    @Test("reply(batch:) reaches the backend's completeBatch override")
    func batchCompleteReachesOverride() async throws {
        let spy = DispatchSpyBackend()
        let kit = QueueKit(backend: spy)
        _ = try await kit.reply(batch: [(jobID: JobID(rawValue: "j1"), status: .done)])
        #expect(spy.calls == ["completeBatch"], "the default would loop complete instead")
    }

    @Test("count probes reach the backend's overrides")
    func countProbesReachOverrides() async throws {
        let spy = DispatchSpyBackend()
        let kit = QueueKit(backend: spy)
        let stream = StreamID(rawValue: "s")
        _ = try await kit.pendingCount(stream: stream)
        _ = try await kit.inFlightCount()
        _ = try await kit.inFlightCount(stream: stream)
        _ = try await kit.outstandingCount()
        _ = try await kit.outstandingCount(stream: stream)
        #expect(spy.calls == [
            "pendingCount(stream:)",
            "inFlightCount",
            "inFlightCount(stream:)",
            "outstandingCount",
            "outstandingCount(stream:)",
        ])
    }

    /// The default purge removes nothing and records nothing, so only the
    /// override can put `purgeCompleted` in the log (QUEUEKIT_SPEC B-10).
    @Test("purgeCompleted reaches the backend's override")
    func purgeCompletedThroughTheFacadeRunsTheConformerOverride() async throws {
        let spy = DispatchSpyBackend()
        let kit = QueueKit(backend: spy)
        _ = try await kit.purgeCompleted(stream: StreamID(rawValue: "s"), submittedBefore: Date(timeIntervalSince1970: 0), limit: 1)
        #expect(spy.calls == ["purgeCompleted"])
    }

    /// The default throws, so only the override can return and log the call.
    @Test("newestSubmittedAt reaches the backend's override")
    func newestSubmittedAtThroughTheExistentialRunsTheConformerOverride() async throws {
        let spy = DispatchSpyBackend()
        let backend: any QueueBackend = spy
        #expect(try await backend.newestSubmittedAt(stream: StreamID(rawValue: "s")) == nil)
        #expect(spy.calls == ["newestSubmittedAt(stream:)"])
    }

    @Test("release reaches the backend's override")
    func releaseThroughTheFacadeRunsTheConformerOverride() async throws {
        let spy = DispatchSpyBackend()
        let kit = QueueKit(backend: spy)
        try await kit.release(JobID(rawValue: "j1"), session: SessionID.mint())
        #expect(spy.calls == ["release"])
    }
}
