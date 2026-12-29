// PreEncryptionOrphanGuardTests.swift
//
// The pre-encryption orphan guard at the PersistenceKitSQLite entry points
// (contract: preencryption-orphan-guard, Swift port).
//
// An orphan is an estate that was moved aside for encryption and not yet put
// back: `<estate>.pre-encryption` exists and nothing is at the canonical estate
// path, or only a zero-length regular file with one link is there (R-123). An
// open that created a fresh estate there, or opened the zero-length file as a
// new empty database, would silently start an empty estate beside the real one.
// Every entry point that is about to open or create a file therefore calls
// EstateEncryptionMigrator.checkPreEncryptionOrphan(at:) first and refuses with
// the guard's own text. The refusal happens before anything is written: no
// estate file, no shard file, and the directory listing is unchanged apart from
// the aside and any zero-length canonical file the test planted.
//
// The guard's text is taken from the published guard on the same path inside
// each test, never copied here, so a change to the message in EstateEncryption
// cannot leave this suite asserting stale text.
//
// Vector ids:
//   V1   SQLiteStorage.init, plaintext config, orphan                  -> refused
//   V2   SQLiteStorage.init, row-encryption config, orphan             -> refused
//   V3   SQLiteStorage.init, full-database key, orphan                 -> refused
//   V4   control: SQLiteStorage.init in an empty directory             -> estate created
//   V5   control: estate present + aside + `.encrypting` present       -> opens
//   V6   SQLiteShard.init at an orphaned shard path                    -> refused
//   V7   SQLiteStorage.mergeShard, shard absent, shard aside present   -> refused
//   V8   control: plaintext SQLiteShard create then mergeShard         -> works
//   V9   SQLiteConnection.reopen after close, orphan (Swift only)      -> refused
//   V10  SQLiteConnection.reopenAfterGeometrySwap after close (Swift only) -> refused
//   V11  SQLiteStorage.init, plaintext config, zero-length estate + aside  -> refused (R-123)
//   V12  SQLiteStorage.init, full-database key, zero-length estate + aside -> refused (R-123)
//   V13  SQLiteStorage.init, row-encryption config, zero-length + aside    -> refused (R-123)
//   V14  SQLiteConnection.reopen after close, zero-length + aside (Swift only) -> refused (R-123)
//   V15  SQLiteConnection.reopenAfterGeometrySwap after close, zero-length + aside (Swift only) -> refused (R-123)
//   V16  SQLiteShard.init over a zero-length shard + aside                 -> refused (R-123)
//   V17  SQLiteStorage.mergeShard, zero-length shard + aside               -> refused, not attached (R-123)
//   V18  SQLiteStorage.init, full-database key, zero-length estate + non-empty -wal + aside -> refused (R-123)
//   V19  control (R-123): zero-length estate, no aside                     -> opens
//   V20  SQLiteStorage.init, plaintext config, zero-length estate + non-empty -wal + aside -> refused (R-123)
//   V21  control (R-123): SQLiteStorage.init, plaintext config, zero-length estate + non-empty -wal, no aside -> refused as not plaintext

import Testing
import Foundation
import EstateEncryption
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport

@Suite("SQLite pre-encryption orphan guard", .persistenceScratchDirectory)
struct PreEncryptionOrphanGuardTests {

    // MARK: - SQLiteStorage.init (S1): the open path, every encryption config

    /// V1: a plaintext open with the aside present and no estate is refused
    /// with the guard's text. The estate path is not created, and the directory
    /// holds only the aside.
    @Test func v1OpenOrphanPlaintextIsRefused() async throws {
        let dir = try PersistenceScratchDirectory.directory("v1")
        let url = dir.appendingPathComponent("estate.sqlite")
        let aside = try plantAside(of: url)

        try await expectRefusal(at: url, aside: aside, "V1") {
            _ = try SQLiteStorage(configuration: configuration(url))
        }
        #expect(!exists(url), "the refused open did not create the estate")
        // Bound before the comparison so a failure prints the names actually found.
        let names = try listing(dir)
        #expect(names == [aside.lastPathComponent], "the directory is unchanged")
    }

    /// V2: the same orphan refused under row encryption. The row-encryption
    /// config has no whole-file key, so the refusal comes from the connection
    /// open, not from the file-state check.
    @Test func v2OpenOrphanRowEncryptionIsRefused() async throws {
        let dir = try PersistenceScratchDirectory.directory("v2")
        let url = dir.appendingPathComponent("estate.sqlite")
        let aside = try plantAside(of: url)

        try await expectRefusal(at: url, aside: aside, "V2") {
            _ = try SQLiteStorage(configuration: configuration(url, EstateEncryptionConfig(.rowEncryption)))
        }
        #expect(!exists(url), "the refused open did not create the estate")
        // Bound before the comparison so a failure prints the names actually found.
        let names = try listing(dir)
        #expect(names == [aside.lastPathComponent], "the directory is unchanged")
    }

    /// V3: the same orphan refused under a full-database key. The key is only
    /// applied after the open, so the refusal must come before the key is used.
    @Test func v3OpenOrphanFullDatabaseIsRefused() async throws {
        let dir = try PersistenceScratchDirectory.directory("v3")
        let url = dir.appendingPathComponent("estate.sqlite")
        let aside = try plantAside(of: url)

        try await expectRefusal(at: url, aside: aside, "V3") {
            _ = try SQLiteStorage(configuration: configuration(url, .fullDatabase(key: Self.key)))
        }
        #expect(!exists(url), "the refused open did not create the estate")
        // Bound before the comparison so a failure prints the names actually found.
        let names = try listing(dir)
        #expect(names == [aside.lastPathComponent], "the directory is unchanged")
    }

    /// V4 (control): with nothing planted, the open creates the estate and it
    /// round-trips a row. The guard must not refuse a fresh directory.
    @Test func v4ControlOpenInEmptyDirectoryCreatesTheEstate() async throws {
        let dir = try PersistenceScratchDirectory.directory("v4")
        let url = dir.appendingPathComponent("estate.sqlite")

        let storage = try await openEstate(url)
        _ = try await storage.rowStore.insert(table: "items", values: ["id": .text("a"), "val": .text("new")])
        #expect(try await val(storage, "a") == "new")
        await storage.close()
        #expect(exists(url), "the estate was created")
    }

    /// V5 (control): an estate that is present is never an orphan, even with
    /// the aside and an in-progress `.encrypting` file beside it. The open
    /// succeeds and the existing rows are still there.
    @Test func v5ControlEncryptingInProgressDoesNotBlockOpen() async throws {
        let dir = try PersistenceScratchDirectory.directory("v5")
        let url = dir.appendingPathComponent("estate.sqlite")
        let first = try await openEstate(url)
        _ = try await first.rowStore.insert(table: "items", values: ["id": .text("a"), "val": .text("before")])
        await first.close()

        _ = try plantAside(of: url)
        // The migration's in-progress file, named as EstateEncryption names it.
        try Self.orphanBytes.write(to: URL(fileURLWithPath: url.path + ".encrypting"))

        let reopened = try await openEstate(url)
        #expect(try await val(reopened, "a") == "before", "the existing estate opens and reads")
        await reopened.close()
    }

    // MARK: - SQLiteShard.init (S4): the shard writer

    /// V6: a shard whose name has an aside and no shard file is refused before
    /// the shard's exclusive create claims the name. The shard path is not created.
    @Test func v6ShardCreateOrphanIsRefused() async throws {
        let dir = try PersistenceScratchDirectory.directory("v6")
        let shardURL = dir.appendingPathComponent("shard.sqlite")
        let aside = try plantAside(of: shardURL)
        let estateConfig = configuration(dir.appendingPathComponent("estate.sqlite"))

        try await expectRefusal(at: shardURL, aside: aside, "V6") {
            _ = try SQLiteShard(url: shardURL, configuration: estateConfig)
        }
        #expect(!exists(shardURL), "the refused shard create did not claim the shard path")
        // Bound before the comparison so a failure prints the names actually found.
        let names = try listing(dir)
        #expect(names == [aside.lastPathComponent], "the directory is unchanged")
    }

    // MARK: - SQLiteStorage.mergeShard (S5): the merge's attach

    /// V7: a merge of a shard path that is absent but has an aside is refused
    /// before the ATTACH. ATTACH would create the shard file, so the absence of
    /// the shard path after the refusal is the evidence that the ATTACH did not run.
    @Test func v7MergeOrphanShardIsRefusedAndNotAttached() async throws {
        let dir = try PersistenceScratchDirectory.directory("v7")
        let estate = try await openEstate(dir.appendingPathComponent("estate.sqlite"))
        let shardURL = dir.appendingPathComponent("estate.shard.sqlite")
        let aside = try plantAside(of: shardURL)

        try await expectRefusal(at: shardURL, aside: aside, "V7") {
            try await estate.mergeShard(url: shardURL, copySQL: [Self.copyItems])
        }
        #expect(!exists(shardURL), "the refused merge did not attach the shard path")
        let shardNames = try listing(dir).filter { $0.hasPrefix("estate.shard") }
        #expect(shardNames == [aside.lastPathComponent], "no shard file was created beside the aside")
        await estate.close()
    }

    // MARK: - Control: shard create and merge still work

    /// V8 (control): a plaintext shard with no aside is created, written, and
    /// merged into a plaintext estate. The guard must not refuse a shard whose
    /// name is free. This is the shard path the guard sits in front of, run end to end.
    @Test func v8ControlPlaintextShardCreateAndMergeStillWork() async throws {
        let dir = try PersistenceScratchDirectory.directory("v8")
        let estate = try await openEstate(dir.appendingPathComponent("estate.sqlite"))
        let shardURL = dir.appendingPathComponent("estate.shard.sqlite")

        let shard = try SQLiteShard(url: shardURL, configuration: estate.configuration)
        try shard.exec(Self.shardDDL)
        try shard.insert(table: "items", columns: ["id", "val"], rows: [[.text("s"), .text("shard")]])
        shard.close()

        try await estate.mergeShard(url: shardURL, copySQL: [Self.copyItems])
        #expect(try await val(estate, "s") == "shard", "the shard's row was merged into the estate")
        await estate.close()
    }

    // MARK: - SQLiteConnection reopen paths (S2, S3): Swift only

    /// V9: an estate that was open is closed, its file is removed, and an aside
    /// is left in its place. The reopen (the post-VACUUM path) is refused, and
    /// it does not create the estate file.
    @Test func v9ReopenAfterCloseRefusesAnOrphanedEstate() async throws {
        let dir = try PersistenceScratchDirectory.directory("v9")
        let url = dir.appendingPathComponent("estate.sqlite")
        let storage = try await openEstate(url)
        await storage.close()
        // The backend actor owns the connection; reading the `let` takes an actor hop.
        let connection = await storage.backend.connection
        defer { connection.close() }

        try removeEstateFiles(url)
        let aside = try plantAside(of: url)

        try await expectRefusal(at: url, aside: aside, "V9") {
            try connection.reopen()
        }
        #expect(!exists(url), "the refused reopen did not create the estate")
    }

    /// V10: the same setup through the geometry-normalization reopen. That path
    /// has its own SQLiteOpen.sqliteOpenV2 call and must carry the guard too.
    @Test func v10GeometryReopenAfterCloseRefusesAnOrphanedEstate() async throws {
        let dir = try PersistenceScratchDirectory.directory("v10")
        let url = dir.appendingPathComponent("estate.sqlite")
        let storage = try await openEstate(url)
        await storage.close()
        // The backend actor owns the connection; reading the `let` takes an actor hop.
        let connection = await storage.backend.connection
        defer { connection.close() }

        try removeEstateFiles(url)
        let aside = try plantAside(of: url)

        try await expectRefusal(at: url, aside: aside, "V10") {
            try connection.reopenAfterGeometrySwap()
        }
        #expect(!exists(url), "the refused geometry reopen did not create the estate")
    }
}
