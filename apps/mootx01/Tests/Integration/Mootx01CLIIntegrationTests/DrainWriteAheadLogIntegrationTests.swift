// DrainWriteAheadLogIntegrationTests.swift
//
// `mootx01 drain` ends with the estate closed: by the time it has said its
// last line ("duties settled for …"), which the benchmark harness takes as the
// signal to stop the process, no SQLite write-ahead-log sidecar (`*-wal`,
// `*-shm`) is left in the estate directory. A stash refuses a directory that
// still carries one.
//
// An integration test: it provisions a real SQLite estate on disk under the
// test's own catalog scope (`.catalogScope`), runs the real drain finisher in-process
// (which pays production duties before closing), and checks the file system for
// sidecars after drain. The subject rider is off for the drain
// (`MOOTX01_SUBJECT_RIDER=0`): with it on, the subject-backfill duty asks the
// machine's on-device language model for each drawer's subject, a call that
// sets no deadline of its own; this test is about write-ahead logs, not
// subjects, so it does not depend on that model. Drain reads that variable from the
// process environment (`ToolProjection.subjectRiderEnabled`), not through the CLI's
// environment seam, so this test sets it on the process
// (`DrainDutyPassFixture.withSubjectRiderOff`).
// Suites in this target that read the process environment while they run carry
// `.sharesProcessEnvironment` (a CLI run's `Mootx01Environment.current` falls back to it,
// code inside a run reads it directly, and a child process inherits it). The write runs
// inside `ProcessEnvironmentGate.exclusive`, so none of those suites runs meanwhile
// (see ProcessEnvironmentGate.swift).

#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
import LocusKit
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

/// The sidecar listing taken inside the `settled` callback.
private final class SidecarsBox: @unchecked Sendable {
    private let lock = NSLock()
    private var value: [String]?
    func set(_ names: [String]) { lock.withLock { value = names } }
    func get() -> [String]? { lock.withLock { value } }
}

@Suite("mootx01 drain leaves no write-ahead log behind", .catalogScope, .quietOutput)
struct DrainWriteAheadLogIntegrationTests {

    @Test func drainLeavesNoWriteAheadLogBehind() async throws {
        let root = try #require(CatalogScope.root)
        let estatesDir = root.appendingPathComponent("estates", isDirectory: true)
        try FileManager.default.createDirectory(at: estatesDir, withIntermediateDirectories: true)

        // A transient estate with a few drawers, written and closed cleanly.
        let selector = estatesDir.appendingPathComponent("drain-wal").path
        let record = try EstateCatalog.open(selecting: selector).active
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        let kit = GeniusLocusKit()
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: record.databaseURL))
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: record.databaseURL)))
        let handle = try await kit.provision(
            newDatabase: newDatabase,
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "drain-wal-tests"),
            params: EstateProvisionParams(
                estateName: "drain-wal", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic],
            now: testNow)
        _ = try await kit.captureBatch(handle, (1...4).map { i in
            CaptureFrame(
                content: "Drain WAL fixture drawer number \(i) about furnace anneal schedules.",
                channel: .typed, room: "drain-wal", latticeAnchor: .udc("000"),
                addedBy: "drain-wal-tests", embeddingModelID: "test-model-v1")
        }, now: Date(timeIntervalSince1970: 1_700_000_000))
        try await kit.close(handle)
        #expect(DrainCommand.walSidecars(in: record.directory).isEmpty,
            "the fixture itself closed clean")

        // Observed at the instant the last line is written, which is when the
        // harness stops the process: the finisher's own objects are still
        // alive then, so only an explicit close can have removed the sidecars.
        let atSettled = SidecarsBox()
        try await DrainDutyPassFixture.withSubjectRiderOff {
            try await DrainCommand.drain(db: selector) { estate in
                atSettled.set(DrainCommand.walSidecars(in: estate.directory))
            }
        }

        let left = try #require(atSettled.get(), "the settled line was never written")
        #expect(left.isEmpty, "drain announced settlement with write-ahead-log sidecars still present: \(left)")
        #expect(FileManager.default.fileExists(atPath: record.databaseURL.path))
    }
}
#endif
