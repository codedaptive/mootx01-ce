// StorageMaintenanceTests.swift
//
// StorageMaintenance contract coverage (GLK shared-content 1.1, P5):
// WAL checkpoint + VACUUM release freed pages to the FILESYSTEM, with
// quiescence, disk-capacity, progress, cancellation, and post-operation
// introspection contracts, plus the explicit in-memory no-op behaviour.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SQLCipher
import PersistenceKitTestSupport
@testable import PersistenceKitSQLite

@Suite("StorageMaintenance", .serialized, .persistenceScratchDirectory)
struct StorageMaintenanceTests {

    // MARK: - Reclamation

    @Test func vacuumReleasesFreedPagesToTheFilesystem() async throws {
        let (storage, url) = try makeStorage()
        try await storage.open(schema: schema)
        try await churn(storage)

        // Deleted pages are reclaimable but NOT yet released.
        let estimate = try await storage.estimatedReclaimableBytes()
        #expect(estimate > 0)

        let report = try await storage.performMaintenance()
        #expect(report.backend == "sqlite")
        #expect(report.performed)
        #expect(report.note == nil)
        #expect(report.freelistPagesBefore > 0)
        #expect(report.freelistPagesAfter == 0)
        #expect(report.pageCountAfter < report.pageCountBefore)
        #expect(report.walBytesAfter == 0)
        #expect(report.reclaimedBytes > 0)
        #expect(report.fileSizeBytesAfter + report.walBytesAfter
            < report.fileSizeBytesBefore + report.walBytesBefore)
        #expect(report.durationSeconds >= 0)

        // The report's after-size is the REAL file size on disk.
        let onDisk = try FileManager.default
            .attributesOfItem(atPath: url.path)[.size] as? Int64
        #expect(onDisk == report.fileSizeBytesAfter)

        // Post-maintenance the estimate collapses to ~0 (no freelist, no WAL).
        #expect(try await storage.estimatedReclaimableBytes() == 0)

        // Data written before maintenance is untouched (VACUUM is lossless):
        // the table is still queryable and empty exactly as churn left it.
        #expect(try await storage.rowStore.count(table: "bulk", where: nil) == 0)
        await storage.close()
    }

    // MARK: - Progress

    @Test func progressReportsAllPhasesInOrder() async throws {
        let (storage, _) = try makeStorage()
        try await storage.open(schema: schema)
        try await churn(storage)

        final class PhaseLog: @unchecked Sendable {
            private let lock = NSLock()
            private var phases: [StorageMaintenancePhase] = []
            func append(_ phase: StorageMaintenancePhase) {
                lock.lock(); phases.append(phase); lock.unlock()
            }
            var snapshot: [StorageMaintenancePhase] {
                lock.lock(); defer { lock.unlock() }; return phases
            }
        }
        let log = PhaseLog()
        _ = try await storage.performMaintenance(
            progress: { log.append($0.phase) },
            shouldCancel: nil)
        #expect(log.snapshot == [.preflight, .walCheckpoint, .vacuum, .introspection])
        await storage.close()
    }

    // MARK: - Cancellation

    @Test func cancellationIsHonouredAtThePhaseBoundary() async throws {
        let (storage, _) = try makeStorage()
        try await storage.open(schema: schema)
        try await churn(storage)

        // Cancel at the third boundary — the VACUUM phase. The checkpoint
        // has run; the freelist must be UNTOUCHED (no partial reclaim).
        final class Counter: @unchecked Sendable {
            private let lock = NSLock()
            private var count = 0
            func next() -> Int { lock.lock(); defer { lock.unlock() }; count += 1; return count }
        }
        let counter = Counter()
        await #expect(throws: StorageMaintenanceError.cancelled(atPhase: .vacuum)) {
            _ = try await storage.performMaintenance(
                progress: nil,
                shouldCancel: { counter.next() >= 3 })
        }
        // Freelist pages still awaiting reclaim — cancellation lost nothing.
        #expect(try await storage.estimatedReclaimableBytes() > 0)
        await storage.close()
    }

    // MARK: - Quiescence

    @Test func openTransactionIsRejectedNotQuiescent() async throws {
        let (storage, _) = try makeStorage()
        try await storage.open(schema: schema)

        _ = try await storage.transaction(isolation: .serializable) { _ in
            // The estate connection holds an open transaction here; the
            // maintenance pass must refuse rather than deadlock or corrupt.
            await #expect(throws: StorageMaintenanceError.notQuiescent(
                reason: "a transaction is open on the estate connection")) {
                _ = try await storage.performMaintenance()
            }
        }
        // After the transaction commits, maintenance proceeds normally.
        let report = try await storage.performMaintenance()
        #expect(report.performed)
        await storage.close()
    }

    // MARK: - VACUUM destination permissions

    /// Mechanism pin: the VACUUM INTO destination is pre-created as an
    /// EMPTY owner-only (0600) file, SQLite ACCEPTS that pre-created empty
    /// destination (sqlite3RunVacuum rejects only a non-empty file), and the
    /// 0600 mode survives SQLite's own open + write — POSIX open(2) applies
    /// its mode argument only at file creation. Asserted on the real file at
    /// creation and after the real VACUUM INTO has written through it, so the
    /// copy is owner-only at every observable point of its lifetime.
    @Test func vacuumDestinationIsOwnerOnlyForItsWholeLifetime() throws {
        let dir = try PersistenceScratchDirectory.directory("pk-vacuum-perms")
        let srcURL = dir.appendingPathComponent("src.sqlite")
        let destURL = dir.appendingPathComponent(".vacuum-test.sqlite")

        // Source database with real content to compact.
        var handle: OpaquePointer?
        let flags = SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE
        try #require(try SQLiteOpen.sqliteOpenV2(srcURL.path, &handle, flags, nil) == SQLITE_OK)
        defer { sqlite3_close(handle) }
        try #require(sqlite3_exec(
            handle,
            "CREATE TABLE t (x TEXT); INSERT INTO t VALUES ('payload');",
            nil, nil, nil) == SQLITE_OK)

        // Pre-created destination: exists, empty, owner-only from creation.
        try SQLiteBackend.createOwnerOnlyVacuumDestination(at: destURL)
        #expect(posixMode(destURL.path) == 0o600)
        let sizeBefore = (try? FileManager.default
            .attributesOfItem(atPath: destURL.path))?[.size] as? Int64
        #expect(sizeBefore == 0)

        // The real VACUUM INTO accepts the pre-created empty file and writes
        // through it without resetting the mode.
        #expect(sqlite3_exec(handle, "VACUUM INTO \(SQLQuoting.stringLiteral(destURL.path))", nil, nil, nil) == SQLITE_OK)
        #expect(posixMode(destURL.path) == 0o600,
                "0600 must survive SQLite's open+write of the destination")
        let sizeAfter = (try? FileManager.default
            .attributesOfItem(atPath: destURL.path))?[.size] as? Int64
        #expect((sizeAfter ?? 0) > 0, "SQLite must have genuinely written the copy")
    }

    /// End-to-end: a full maintenance cycle still compacts (guard
    /// against fixing permissions by breaking compaction), leaves the estate
    /// file family owner-only after the atomic swap, and leaves no temp
    /// `.vacuum-*` files behind. The swap (`.usingNewMetadataOnly`) carries
    /// the destination's pre-created 0600 mode onto the estate path and
    /// `reopen()` re-asserts it.
    @Test func maintenanceLeavesEstateFilesOwnerOnlyAndCompactionStillWorks() async throws {
        let (storage, url) = try makeStorage()
        try await storage.open(schema: schema)
        try await churn(storage)

        let report = try await storage.performMaintenance()
        #expect(report.performed)
        #expect(report.reclaimedBytes > 0)

        // Post-swap: estate file and any live sidecars are owner-only.
        for suffix in ["", "-wal", "-shm"] {
            let path = url.path + suffix
            guard FileManager.default.fileExists(atPath: path) else { continue }
            #expect(posixMode(path) == 0o600,
                    "estate file\(suffix.isEmpty ? "" : " sibling \(suffix)") must be 0600 after the swap")
        }
        // No temp destination (or its journal siblings) left behind.
        let leftovers = try FileManager.default
            .contentsOfDirectory(atPath: url.deletingLastPathComponent().path)
            .filter { $0.hasPrefix(".vacuum-") }
        #expect(leftovers.isEmpty, "no .vacuum-* temp files may survive maintenance")
        // Data intact exactly as churn left it.
        #expect(try await storage.rowStore.count(table: "bulk", where: nil) == 0)
        await storage.close()
    }

    // MARK: - Explicit in-memory behaviour

    @Test func inMemoryBackendIsAnExplicitNoOp() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: schema)
        #expect(try await storage.estimatedReclaimableBytes() == 0)
        let report = try await storage.performMaintenance()
        #expect(report.backend == "inmemory")
        #expect(report.performed == false)
        #expect(report.note != nil)
        #expect(report.reclaimedBytes == 0)
        await storage.close()
    }
}
