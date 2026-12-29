import CorpusKitTestSupport
import Foundation
#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#endif
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import Synchronization
import Testing

@testable import CorpusKit

extension CrashRecoveryReclaimTests {
    /// Failure switches that a barrier script sets from inside its poll.
    final class BarrierScriptFlags: Sendable {
        let failReply = Mutex<Bool>(false)
        let failClaim = Mutex<Bool>(false)
    }

    /// A queue backend whose outstanding polls run the test's script. The script receives the attempt
    /// number and the real backend, and returns the count that attempt reads. The flags inject
    /// busy errors for claims and non-busy errors for batch replies; other calls forward unchanged.
    actor BarrierScriptedBackend: QueueBackend {
        private let inner: any QueueBackend
        private let flags: BarrierScriptFlags
        private let script: @Sendable (_ attempt: Int, _ real: any QueueBackend) async throws -> Int
        private(set) var attempts = 0

        init(inner: any QueueBackend, flags: BarrierScriptFlags,
             script: @escaping @Sendable (_ attempt: Int, _ real: any QueueBackend) async throws -> Int) {
            self.inner = inner
            self.flags = flags
            self.script = script
        }

        func write(_ job: Job) async throws { try await inner.write(job) }
        func writeBatch(_ jobs: [Job]) async throws -> Int { try await inner.writeBatch(jobs) }
        func drainAvailable(limit: Int) async throws -> [(job: Job, sessionID: SessionID)] {
            if flags.failClaim.withLock({ $0 }) { throw StorageError.backendError(underlying: "database is locked") }
            return try await inner.drainAvailable(limit: limit)
        }
        func drainAvailable(stream: StreamID, limit: Int) async throws -> [(job: Job, sessionID: SessionID)] {
            if flags.failClaim.withLock({ $0 }) { throw StorageError.backendError(underlying: "database is locked") }
            return try await inner.drainAvailable(stream: stream, limit: limit)
        }
        func pendingCount() async throws -> Int { try await inner.pendingCount() }
        func pendingCount(stream: StreamID) async throws -> Int { try await inner.pendingCount(stream: stream) }
        func watch(handler: @escaping @Sendable (Job, SessionID) async throws -> Void) async throws {
            try await inner.watch(handler: handler)
        }
        func complete(_ jobID: JobID, status: ObservationStatus, artifacts: [ArtifactRef]) async throws {
            try await inner.complete(jobID, status: status, artifacts: artifacts)
        }
        func completeBatch(_ completions: [(jobID: JobID, status: ObservationStatus)]) async throws -> Int {
            if flags.failReply.withLock({ $0 }) {
                throw StorageError.backendError(underlying: "synthetic terminal reply failure")
            }
            return try await inner.completeBatch(completions)
        }
        func inFlight() async throws -> [Job] { try await inner.inFlight() }
        func inFlightCount() async throws -> Int { try await inner.inFlightCount() }
        func inFlightCount(stream: StreamID) async throws -> Int { try await inner.inFlightCount(stream: stream) }
        func completed(streamID: StreamID?) async throws -> [Job] { try await inner.completed(streamID: streamID) }
        func outstandingCount() async throws -> Int { try await inner.outstandingCount() }

        /// One barrier attempt: counts the attempt, then runs the script for it.
        func outstandingCount(stream: StreamID) async throws -> Int {
            attempts += 1
            return try await script(attempts, inner)
        }
    }

    /// Raised when a scripted wait does not see its terminal write inside the cleanup bound.
    struct BarrierCommitWaitTimedOut: Error, CustomStringConvertible {
        let label: String
        var description: String { "no barrier-commit event matched within its bound: \(label)" }
    }

    /// Scripts the barrier's polls. Each poll of the outstanding count is one attempt of the
    /// barrier's wait. The first attempt reads the count while terminal write 1 is held, releases
    /// that write, and returns only after terminal write 2 has run, so the first commit's completion
    /// lands inside that attempt. The next attempt waits until terminal write 3 has run, then reads the
    /// count through the queue's own connection. Each attempt also records the outstanding count the
    /// independent peer connection reads, which reports committed state only.
    actor BarrierCommitPollingBackend: QueueBackend {
        private let inner: any QueueBackend
        private let peer: any QueueBackend
        private let gate: BarrierCommitGate
        private(set) var attempts = 0
        private(set) var committedDepthAtAttempts: [Int] = []
        private var awaitedFinalWrite = false

        init(inner: any QueueBackend, peer: any QueueBackend, gate: BarrierCommitGate) {
            self.inner = inner
            self.peer = peer
            self.gate = gate
        }

        func write(_ job: Job) async throws { try await inner.write(job) }
        func writeBatch(_ jobs: [Job]) async throws -> Int { try await inner.writeBatch(jobs) }
        func drainAvailable(limit: Int) async throws -> [(job: Job, sessionID: SessionID)] {
            try await inner.drainAvailable(limit: limit)
        }
        func drainAvailable(stream: StreamID, limit: Int) async throws -> [(job: Job, sessionID: SessionID)] {
            try await inner.drainAvailable(stream: stream, limit: limit)
        }
        func pendingCount() async throws -> Int { try await inner.pendingCount() }
        func pendingCount(stream: StreamID) async throws -> Int { try await inner.pendingCount(stream: stream) }
        func watch(handler: @escaping @Sendable (Job, SessionID) async throws -> Void) async throws {
            try await inner.watch(handler: handler)
        }
        func complete(_ jobID: JobID, status: ObservationStatus, artifacts: [ArtifactRef]) async throws {
            try await inner.complete(jobID, status: status, artifacts: artifacts)
        }
        func completeBatch(_ completions: [(jobID: JobID, status: ObservationStatus)]) async throws -> Int {
            try await inner.completeBatch(completions)
        }
        func inFlight() async throws -> [Job] { try await inner.inFlight() }
        func inFlightCount() async throws -> Int { try await inner.inFlightCount() }
        func inFlightCount(stream: StreamID) async throws -> Int { try await inner.inFlightCount(stream: stream) }
        func completed(streamID: StreamID?) async throws -> [Job] { try await inner.completed(streamID: streamID) }
        func outstandingCount() async throws -> Int { try await inner.outstandingCount() }

        /// One barrier attempt. Records the peer's committed outstanding count at the point the
        /// attempt reads the queue: before any commit on the first attempt, and after commit 2 and
        /// before commit 3 on the attempt that waits for write 3.
        func outstandingCount(stream: StreamID) async throws -> Int {
            attempts += 1
            if attempts == 1 {
                committedDepthAtAttempts.append(try await peer.outstandingCount(stream: stream))
                let outstanding = try await inner.outstandingCount(stream: stream)
                gate.release(terminal: 1)
                try await gate.awaitTerminalWritten(2)
                return outstanding
            }
            if !awaitedFinalWrite {
                awaitedFinalWrite = true
                try await gate.awaitTerminalWritten(3)
            }
            committedDepthAtAttempts.append(try await peer.outstandingCount(stream: stream))
            return try await inner.outstandingCount(stream: stream)
        }
    }
}
