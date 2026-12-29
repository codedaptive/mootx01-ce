// ExportDestinationTests+Cleanup.swift
//
// A failed export removes the destination it created and nothing else, and a stale `-wal`,
// `-journal` or `-shm` beside an absent destination is refused and kept. Default lane.

import Foundation
import SQLCipher
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

/// A collation comparator that treats every pair of strings as equal. The seed
/// index only needs the collation to exist on its connection. Nothing searches
/// the index, so the comparator needs no order.
private let everythingEqualCollation: @convention(c) (
    UnsafeMutableRawPointer?, Int32, UnsafeRawPointer?, Int32, UnsafeRawPointer?
) -> Int32 = { _, _, _, _, _ in 0 }

/// A plaintext estate at `dir/source.sqlite` whose export fails after the
/// destination has been created.
///
/// The export opens the source on a fresh connection, which registers no
/// collations. The index below uses `exportfail`, which only the seed connection
/// registers. The seed can create the index. The export cannot: `sqlcipher_export`
/// runs the source's CREATE INDEX statements against the destination after the
/// ATTACH has created it, and that statement fails with "no such collation
/// sequence". The failure comes from the export itself, so the test needs no
/// seam in the library.
private func plaintextSourceWhoseExportFails(in dir: URL) throws -> URL {
    let source = dir.appendingPathComponent("source.sqlite")
    let seed = try Migrator.openRaw(path: source.path)
    defer { sqlite3_close_v2(seed) }
    try #require(
        sqlite3_create_collation(seed, "exportfail", SQLITE_UTF8, nil, everythingEqualCollation)
            == SQLITE_OK,
        "test premise: the seed connection could not register the collation")
    try Migrator.exec(
        seed,
        sql: """
            CREATE TABLE t (s TEXT COLLATE exportfail);
            CREATE INDEX ix_t_s ON t (s);
            INSERT INTO t VALUES ('a'), ('b');
            """,
        step: "seed")
    return source
}

/// Whether `thrown` is the `sqlite` error of the export step. That step runs after
/// the ATTACH has created the destination, so it is the failure the cleanup tests
/// need.
private func failedAtExportStep(_ thrown: (any Error)?) -> Bool {
    guard let error = thrown as? Migrator.MigrationError,
          case let .sqlite(step, _) = error
    else { return false }
    return step == "export"
}

extension ExportDestinationTests {
    /// Refuse a destination with a stale sibling `suffix` beside it and nothing at
    /// the destination path. The export refuses with the existence refusal. The stale
    /// sibling and the source keep their bytes, the destination is not created, and no
    /// entry is added or removed.
    private func refusesAStaleSibling(suffix: String) throws {
        let dir = try destinationScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextSource(in: dir)
        let destination = dir.appendingPathComponent("encrypted.sqlite")
        let sibling = URL(fileURLWithPath: destination.path + suffix)
        let stale = Data("stale \(suffix) bytes".utf8)
        try stale.write(to: sibling)
        let sourceBytes = bytes(at: source)
        let entriesBefore = try directoryEntries(dir)
        #expect(!entryExists(destination.path), "test premise: the destination starts absent")

        let thrown = thrownByExport(from: source, to: destination, key: destinationTestKey)
        #expect(
            thrown as? Migrator.MigrationError == destinationExistsRefusal(),
            "thrown: \(describeThrown(thrown, ifNone: noExportError))")
        #expect(bytes(at: sibling) == stale, "the refused export changed or removed the stale \(suffix)")
        #expect(!entryExists(destination.path), "the refused export created the destination")
        #expect(bytes(at: source) == sourceBytes, "the refused export changed the source bytes")
        let entriesAfter = try directoryEntries(dir)
        #expect(
            entriesAfter == entriesBefore,
            "the refused export changed the directory from \(entriesBefore) to \(entriesAfter)")
    }

    /// A failed export removes the destination it created, and leaves no `-wal` or
    /// `-shm` behind.
    ///
    /// The seed index needs a collation that only the seed connection registers,
    /// so the export fails at its "export" step. That step runs after the ATTACH
    /// has created the destination, so the premise below confirms the failure
    /// came after creation. The directory must hold only the source afterwards.
    @Test func aFailedExportRemovesTheDestinationItCreated() throws {
        let dir = try destinationScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextSourceWhoseExportFails(in: dir)
        let destination = dir.appendingPathComponent("encrypted.sqlite")
        let entriesBefore = try directoryEntries(dir)
        #expect(!entryExists(destination.path), "test premise: the destination starts absent")

        let thrown = thrownByExport(from: source, to: destination, key: destinationTestKey)
        #expect(
            failedAtExportStep(thrown),
            "test premise: the export must fail at its export step, after the ATTACH created the destination; thrown \(describeThrown(thrown, ifNone: noExportError))")
        #expect(!entryExists(destination.path), "a failed export left the destination behind")
        for suffix in ["-wal", "-shm"] {
            let sibling = destination.path + suffix
            #expect(!entryExists(sibling), "a failed export left \(sibling) behind")
        }
        let entriesAfter = try directoryEntries(dir)
        #expect(
            entriesAfter == entriesBefore,
            "the failed export changed the directory from \(entriesBefore) to \(entriesAfter)")
    }

    /// A stale `-wal` beside an absent destination is refused with the existence
    /// refusal, and the stale file keeps its bytes. Opening a zero-length file,
    /// SQLite deletes a `-wal` beside it, so the refusal must come before the
    /// create. The destination is not created.
    @Test func aStaleWalBesideAnAbsentDestinationIsRefusedAndKept() throws {
        try refusesAStaleSibling(suffix: "-wal")
    }

    /// A stale `-journal` beside an absent destination is refused with the existence
    /// refusal and kept, for the same reason as a stale `-wal`.
    @Test func aStaleJournalBesideAnAbsentDestinationIsRefusedAndKept() throws {
        try refusesAStaleSibling(suffix: "-journal")
    }

    /// A stale `-shm` beside an absent destination is refused with the existence
    /// refusal and kept, for the same reason as a stale `-wal`.
    @Test func aStaleShmBesideAnAbsentDestinationIsRefusedAndKept() throws {
        try refusesAStaleSibling(suffix: "-shm")
    }
}
