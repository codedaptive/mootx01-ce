// Past 150 lines: the setup for CrashRecoveryReclaimTests's tests; one file keeps the helpers its tests share.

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
    // ─── Helpers ────────────────────────────────────────────────────────────────

    static let fixedNow = Date(timeIntervalSinceReferenceDate: 1_500_000)

    /// Make a scratch SQLiteStorage in its own subdirectory of the test case's scratch directory.
    /// Returns the storage and the estate directory URL (the SQLite file's parent),
    /// which is also where DrainLease files live.
    func makeScratchStorageWithDir() throws -> (any Storage, URL) {
        let dir = TestScratch.directory
            .appendingPathComponent("corpuskit-reclaim-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let sqliteURL = dir.appendingPathComponent("estate.sqlite3")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: sqliteURL, busyTimeout: 5.0)))
        return (storage, dir)
    }

    /// Write a stale DrainLease file: owner = `pid-99999-dead-drainer`, heartbeat = now - 20s
    /// (well past the default 15 s TTL). The mounting drainer will see this as
    /// absent/stale and successfully acquire the lease.
    func writeStaleEncodeLease(in dir: URL) throws {
        let staleTime = Date().addingTimeInterval(-20)  // 20 s ago — past 15 s TTL
        let text = "pid-99999-dead-drainer\n\(staleTime.timeIntervalSince1970)\n"
        let leaseURL = dir.appendingPathComponent("encode.drain.lease")
        try Data(text.utf8).write(to: leaseURL)
    }

    /// Write a FRESH DrainLease file to simulate a live drainer holding the lease.
    func writeFreshEncodeLease(in dir: URL, owner: String = "pid-12345-live-drainer") throws {
        let freshTime = Date()   // just now — within TTL
        let text = "\(owner)\n\(freshTime.timeIntervalSince1970)\n"
        let leaseURL = dir.appendingPathComponent("encode.drain.lease")
        // In place, not temp-and-rename: a mounted drainer rewrites this file by
        // replace, and an atomic write racing that replace fails with "no such file".
        try Data(text.utf8).write(to: leaseURL)
    }

    #if DEBUG
    /// Raised when an observation a test waits for does not arrive inside its bound.
    struct LeaseObservationTimeout: Error, CustomStringConvertible {
        let label: String
        var description: String { "no drain-lease observation matched within its bound: \(label)" }
    }

    /// The test end of the content engine's drain-lease observer. Snapshots arrive in
    /// the order the worker emitted them, on an unbounded stream, so none is lost
    /// between two waits.
    struct LeaseObservations: Sendable {
        private let events: AsyncStream<ContentDrainLeaseObservation>
        private let continuation: AsyncStream<ContentDrainLeaseObservation>.Continuation

        init() {
            let made = AsyncStream.makeStream(
                of: ContentDrainLeaseObservation.self, bufferingPolicy: .unbounded)
            events = made.stream
            continuation = made.continuation
        }

        /// The engine's callback. Synchronous and nonblocking: it only buffers the snapshot.
        var observer: @Sendable (ContentDrainLeaseObservation) -> Void {
            let continuation = self.continuation
            return { continuation.yield($0) }
        }

        /// Ends the stream once the test is finished with the observer.
        func finish() {
            continuation.finish()
        }

        /// Waits for the first snapshot satisfying `predicate`, consuming earlier
        /// snapshots in order. Bounded: when no match arrives within `timeout`, the
        /// stream is finished so the reader returns, and this throws. A cancelled
        /// caller ends the wait the same way.
        func awaitMatch(
            _ label: String,
            within timeout: Duration,
            where predicate: @escaping @Sendable (ContentDrainLeaseObservation) -> Bool
        ) async throws -> ContentDrainLeaseObservation {
            let events = self.events
            let continuation = self.continuation
            let matched: ContentDrainLeaseObservation? = await withTaskGroup(
                of: ContentDrainLeaseObservation?.self,
                returning: ContentDrainLeaseObservation?.self
            ) { group in
                group.addTask {
                    for await observation in events where predicate(observation) {
                        return observation
                    }
                    return nil
                }
                group.addTask {
                    do {
                        try await Task.sleep(for: timeout)
                    } catch {
                        return nil  // a match ended the wait first, or the caller was cancelled
                    }
                    continuation.finish()  // the bound passed: end the stream so the reader returns
                    return nil
                }
                for await result in group {
                    if let result {
                        group.cancelAll()
                        return result
                    }
                }
                return nil
            }
            guard let matched else {
                try Task.checkCancellation()
                throw LeaseObservationTimeout(label: label)
            }
            return matched
        }
    }

    /// Publishes a live peer lease until the worker's next poll stands down, then
    /// returns that standby snapshot.
    func awaitStandbyUnderLivePeer(
        _ observations: LeaseObservations, in dir: URL, owner: String
    ) async throws -> ContentDrainLeaseObservation {
        // Republishing is a retry, not a wait. The worker reads the lease and then
        // renames its own over it, so one publish can land inside that window and be
        // overwritten. The peer is republished every 200 ms until the standby snapshot
        // arrives; the arrival itself is awaited on the stream, under its bound.
        let republisher = Task {
            while !Task.isCancelled {
                _ = try? await runBlockingTestWork {
                    try publishLeaseAtomically(in: dir, owner: owner, heartbeat: Date())
                }
                _ = try? await Task.sleep(for: .milliseconds(200))
            }
        }
        do {
            let standby = try await observations.awaitMatch(
                "standby under the live peer", within: .seconds(30)
            ) { $0.standbyPolls >= 1 }
            republisher.cancel()
            await republisher.value
            return standby
        } catch {
            republisher.cancel()
            await republisher.value
            throw error
        }
    }

    /// Publishes a lease file atomically, the way DrainLease writes its own: a complete
    /// temp file beside the lease, renamed over it, so a reader sees the old lease or
    /// the new one and never a torn file. The in-place helpers above are not atomic,
    /// so the re-entry test does not use them.
    func publishLeaseAtomically(in dir: URL, owner: String, heartbeat: Date) throws {
        let leaseURL = dir.appendingPathComponent("encode.drain.lease")
        let tempURL = dir.appendingPathComponent(".peer-lease-\(UUID().uuidString).tmp")
        try Data("\(owner)\n\(heartbeat.timeIntervalSince1970)\n".utf8).write(to: tempURL)
        guard rename(tempURL.path, leaseURL.path) == 0 else {
            try? FileManager.default.removeItem(at: tempURL)
            throw CocoaError(.fileWriteUnknown)
        }
    }
    #endif
}
