// MigrationLifecycleTests.swift
//
// Migration lifecycle tests use isolated raw-SQL estates to check rejected-copy
// cleanup, daemon ordering and recovery, bitmap preservation, ciphertext refusal,
// and a step-2 aside hard-link failure without another lane's fixture.
//
// Default lane: unfenced. Every test works in a fresh temporary directory and
// removes it on exit, pass or fail.

import Foundation
import SQLCipher
import EstateEncryption
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

/// The daemon seam records its calls and the filesystem state at each boundary.
private final class LifecycleDaemon: @unchecked Sendable {
    private let lock = NSLock()
    private var recordedEvents: [String] = []
    private var recordedCopyAtStop: Bool?
    private var recordedCiphertextAtStart: Bool?
    private let estate: URL
    private let stopResult: Bool
    private let startResult: Bool

    init(estate: URL, stopResult: Bool = true, startResult: Bool = true) {
        self.estate = estate
        self.stopResult = stopResult
        self.startResult = startResult
    }

    var events: [String] { lock.withLock { recordedEvents } }
    var copyAtStop: Bool? { lock.withLock { recordedCopyAtStop } }
    var ciphertextAtStart: Bool? { lock.withLock { recordedCiphertextAtStart } }

    var control: Migrator.DaemonControl {
        Migrator.DaemonControl(
            isRunning: {
                self.lock.withLock { self.recordedEvents.append("isRunning") }
                return true
            },
            stop: {
                let exists = FileManager.default.fileExists(atPath: self.estate.path + ".encrypting")
                self.lock.withLock {
                    self.recordedEvents.append("stop")
                    self.recordedCopyAtStop = exists
                }
                return self.stopResult
            },
            start: {
                let ciphertext = Migrator.detectEstateFileState(at: self.estate) == .ciphertext
                self.lock.withLock {
                    self.recordedEvents.append("start")
                    self.recordedCiphertextAtStart = ciphertext
                }
                return self.startResult
            })
    }
}

/// One drawer's two stored integers, as read from its row.
private struct StoredDrawer: Equatable {
    let provenance: Int64
    let adjectiveBitmap: Int64
}

/// Read each drawer's stored integers directly, keyed by its id, without
/// interpreting any bits.
private func storedDrawerBitmaps(at estate: URL, keyHex: String? = nil) throws -> [String: StoredDrawer] {
    let db = try Migrator.openRaw(path: estate.path, keyHex: keyHex)
    defer { sqlite3_close_v2(db) }
    var statement: OpaquePointer?
    try #require(sqlite3_prepare_v2(
        db, "SELECT id, provenance, adjectiveBitmap FROM drawers", -1, &statement, nil) == SQLITE_OK)
    let stmt = try #require(statement)
    defer { sqlite3_finalize(stmt) }
    var result: [String: StoredDrawer] = [:]
    var rc = sqlite3_step(stmt)
    while rc == SQLITE_ROW {
        result[String(cString: try #require(sqlite3_column_text(stmt, 0)))] = StoredDrawer(
            provenance: sqlite3_column_int64(stmt, 1), adjectiveBitmap: sqlite3_column_int64(stmt, 2))
        rc = sqlite3_step(stmt)
    }
    try #require(rc == SQLITE_DONE)
    return result
}

@Suite("Migration lifecycle")
struct MigrationLifecycleTests {
    private let key = Data(repeating: 0x42, count: 32)

    /// A missing copied row must reject and remove the copy family, never the original.
    @Test func damagedCopyIsRejectedAndDeletedOriginalSurvives() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swapoutcome")
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent("estate.sqlite")
        let copy = dir.appendingPathComponent("estate.sqlite.encrypting")
        try makePlaintextEstate(at: estate)
        let original = try Data(contentsOf: estate)
        try Migrator.exportEncryptedCopy(from: estate, to: copy, key: key)
        let db = try Migrator.openRaw(path: copy.path, keyHex: Migrator.keyHex(key))
        do {
            defer { sqlite3_close_v2(db) }
            try Migrator.exec(db, sql: "DELETE FROM drawers WHERE id = 1", step: "damage copy")
        }

        let result = Result { try Migrator.verifyEncryptedCopy(original: estate, encryptedCopy: copy, key: key) }
        if case .failure(Migrator.MigrationError.verificationFailed) = result {} else {
            Issue.record("Expected verificationFailed, got \(result)")
        }
        for suffix in ["", "-wal", "-shm", "-journal"] {
            #expect(!FileManager.default.fileExists(atPath: copy.path + suffix))
        }
        #expect(try Data(contentsOf: estate) == original)
    }

    /// The daemon must stop before cloning and restart only over the swapped ciphertext.
    @Test func migrateStopsTheDaemonBeforeTheExportAndRestartsItAfterTheSwap() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swapoutcome")
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent("estate.sqlite")
        try makePlaintextEstate(at: estate)
        let daemon = LifecycleDaemon(estate: estate)
        let result = try Migrator.migrate(
            estateURL: estate, key: key, daemon: daemon.control, trash: Migrator.retainOriginal)
        #expect(daemon.events == ["isRunning", "stop", "start"])
        #expect(daemon.copyAtStop == false)
        #expect(daemon.ciphertextAtStart == true)
        #expect(result.swap.daemonWasRunning && result.swap.daemonRestarted)
    }

    /// A daemon that cannot stop must prevent any export or change to the estate.
    @Test func migrateRefusesWhenTheDaemonWillNotStopAndChangesNothing() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swapoutcome")
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent("estate.sqlite")
        try makePlaintextEstate(at: estate)
        let original = try Data(contentsOf: estate)
        let daemon = LifecycleDaemon(estate: estate, stopResult: false)
        let result = Result {
            try Migrator.migrate(estateURL: estate, key: key, daemon: daemon.control, trash: Migrator.retainOriginal)
        }
        if case .failure(Migrator.MigrationError.swapFailed) = result {} else {
            Issue.record("Expected swapFailed, got \(result)")
        }
        #expect(daemon.events == ["isRunning", "stop"])
        #expect(try Data(contentsOf: estate) == original)
        #expect(!FileManager.default.fileExists(atPath: estate.path + ".encrypting"))
    }

    /// A verification error after stopping must restart the daemon over the unchanged original.
    @Test func aFailureAfterTheStopRestartsTheDaemonOverTheOriginal() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swapoutcome")
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent("estate.sqlite")
        try makePlaintextEstate(at: estate)
        let db = try Migrator.openRaw(path: estate.path)
        do {
            defer { sqlite3_close_v2(db) }
            try Migrator.exec(db, sql: "DROP TABLE recall_trace", step: "remove recall trace")
        }
        let original = try Data(contentsOf: estate)
        let daemon = LifecycleDaemon(estate: estate)
        let result = Result {
            try Migrator.migrate(estateURL: estate, key: key, daemon: daemon.control, trash: Migrator.retainOriginal)
        }
        if case .failure(Migrator.MigrationError.sqlite(let step, _)) = result {
            #expect(step == "count recall_trace")
        } else {
            Issue.record("Expected sqlite count recall_trace, got \(result)")
        }
        #expect(daemon.events == ["isRunning", "stop", "start"])
        #expect(daemon.ciphertextAtStart == false)
        #expect(try Data(contentsOf: estate) == original)
        #expect(!FileManager.default.fileExists(atPath: estate.path + ".encrypting"))
    }

    /// Restart failure is reported without undoing a successful encryption swap.
    @Test func aFailedRestartIsReportedAndDoesNotFailTheMigration() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swapoutcome")
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent("estate.sqlite")
        try makePlaintextEstate(at: estate)
        let daemon = LifecycleDaemon(estate: estate, startResult: false)
        let result = try Migrator.migrate(
            estateURL: estate, key: key, daemon: daemon.control, trash: Migrator.retainOriginal)
        // The restart was attempted over the ciphertext, and its failure is what the outcome reports.
        #expect(daemon.events == ["isRunning", "stop", "start"])
        #expect(daemon.ciphertextAtStart == true)
        #expect(result.swap.daemonWasRunning)
        #expect(!result.swap.daemonRestarted)
        #expect(Migrator.detectEstateFileState(at: estate) == .ciphertext)
    }

    /// Each of the four drawers stands at one of the four provenance sensitivity tiers. The
    /// tier encoding is LocusKit's `Sensitivity` (Provenance.swift: normal 0, elevated 16,
    /// restricted 32, secret 48, in bits 30-35 of the drawer's `provenance` integer); this zone
    /// copies it here as opaque integers, `tier << 30`. Each drawer's `adjectiveBitmap` is a value
    /// a lossy copy would break: a low bit, 2^53 + 1 (lost through a double), the sign bit alone
    /// and every bit set. The test proves each tier's drawer keeps its tier and its bitmap
    /// through the physical clone, row for row.
    @Test func theFourSensitivityTierBitmapsSurviveTheMigration() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swapoutcome")
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent("estate.sqlite")
        try makePlaintextEstate(at: estate)
        let db = try Migrator.openRaw(path: estate.path)
        do {
            defer { sqlite3_close_v2(db) }
            try Migrator.exec(db, sql: """
                DROP TABLE drawers;
                CREATE TABLE drawers (id TEXT PRIMARY KEY, provenance INTEGER, adjectiveBitmap INTEGER);
                INSERT INTO drawers (id, provenance, adjectiveBitmap) VALUES
                    ('normal', 0, 1),
                    ('elevated', 17179869184, 9007199254740993),
                    ('restricted', 34359738368, -9223372036854775808),
                    ('secret', 51539607552, -1);
                """, step: "seed tier drawers")
        }
        let seeded: [String: StoredDrawer] = [
            "normal": StoredDrawer(provenance: 0 << 30, adjectiveBitmap: 1),
            "elevated": StoredDrawer(provenance: 16 << 30, adjectiveBitmap: 9007199254740993),
            "restricted": StoredDrawer(provenance: 32 << 30, adjectiveBitmap: Int64.min),
            "secret": StoredDrawer(provenance: 48 << 30, adjectiveBitmap: -1),
        ]
        let before = try storedDrawerBitmaps(at: estate)
        #expect(before == seeded)
        #expect(before.values.map { ($0.provenance >> 30) & 0x3F }.sorted() == [0, 16, 32, 48])
        _ = try Migrator.migrate(
            estateURL: estate, key: key, daemon: .none, trash: Migrator.retainOriginal)
        let after = try storedDrawerBitmaps(at: estate, keyHex: Migrator.keyHex(key))
        #expect(after == before)
    }

    /// A ciphertext source is refused without changes, and the stopped daemon is restarted.
    @Test func migrateRefusesACiphertextSourceAndRestartsTheDaemon() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swapoutcome")
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent("estate.sqlite")
        let ciphertext = dir.appendingPathComponent("already.sqlite")
        try makePlaintextEstate(at: estate)
        try Migrator.exportEncryptedCopy(from: estate, to: ciphertext, key: key)
        let original = try Data(contentsOf: ciphertext)
        let daemon = LifecycleDaemon(estate: ciphertext)
        let result = Result {
            try Migrator.migrate(estateURL: ciphertext, key: key, daemon: daemon.control, trash: Migrator.retainOriginal)
        }
        if case .failure(Migrator.MigrationError.sourceNotPlaintext(let path)) = result {
            #expect(path == ciphertext.path)
        } else {
            Issue.record("Expected sourceNotPlaintext, got \(result)")
        }
        #expect(daemon.events == ["isRunning", "stop", "start"])
        #expect(try Data(contentsOf: ciphertext) == original)
    }

    /// A step-2 aside hard-link failure unwinds to plaintext; step-3 rename is covered by SwapSeamTests.
    @Test(.enabled(if: geteuid() != 0, "mode 555 does not deny root (euid 0)"))
    func failedSwapUnwindsToThePlaintextOriginal() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swapoutcome")
        defer { try? FileManager.default.removeItem(at: dir) }
        let estateDir = dir.appendingPathComponent("estate", isDirectory: true)
        try FileManager.default.createDirectory(at: estateDir, withIntermediateDirectories: true)
        defer { chmod(estateDir.path, 0o755) }
        let estate = estateDir.appendingPathComponent("estate.sqlite")
        let copy = estateDir.appendingPathComponent("estate.sqlite.encrypting")
        try makePlaintextEstate(at: estate)
        try Migrator.exportEncryptedCopy(from: estate, to: copy, key: key)
        try #require(chmod(estateDir.path, 0o555) == 0)
        #expect(throws: (any Error).self) {
            try Migrator.swapInEncryptedCopyReporting(
                original: estate, encryptedCopy: copy, trash: Migrator.retainOriginal)
        }
        try #require(chmod(estateDir.path, 0o755) == 0)
        #expect(Migrator.detectEstateFileState(at: estate) == .plaintext)
        #expect(try Migrator.verificationCounts(atPath: estate.path).drawers == 3)
    }
}
