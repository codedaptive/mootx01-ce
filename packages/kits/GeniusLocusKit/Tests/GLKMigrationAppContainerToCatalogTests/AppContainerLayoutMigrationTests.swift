#if GLK_MIGRATION_APP_CONTAINER_TO_CATALOG

// AppContainerLayoutMigrationTests.swift
//
// Verifies the app-container → catalog-layout capsule over temporary
// directories: nothing to move on a clean container, a full move that renames
// mootx01.sqlite and its WAL/SHM to the catalog's names with the main
// database last, a partial set moving only what exists, refusal when both
// layouts hold a database, a non-default or transient record left alone,
// resumption after an interrupted move, the key hook running before the
// database moves (and never on a refusal or after a hook failure), and the
// emptied legacy folder being removed while a folder with other content stays.
//
// The tests that take the default hook probe the Keychain read-only for
// accounts no estate has; nothing is minted.

import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import Testing

// The clean, full and partial moves are here; refusal, other records, the key hook and resumption are in
// AppContainerLayoutMigrationTests+RefusalHookAndResume.swift, and the container helpers in the Support file.

@Suite("AppContainerLayoutMigration", .scratchDirectory)
struct AppContainerLayoutMigrationTests {

    @Test("A clean container has nothing to move and is not pending")
    func cleanContainerIsNoOp() throws {
        let (support, configuration) = try makeContainer()
        let record = defaultRecord(configuration: configuration)
        #expect(!AppContainerLayoutMigration.pending(applicationSupportDirectory: support, record: record))
        #expect(try AppContainerLayoutMigration.run(applicationSupportDirectory: support, into: record) == .nothingToMove)
        #expect(!FileManager.default.fileExists(atPath: record.directory.path))
    }

    @Test("The legacy database and its WAL/SHM move under the catalog's names, the database last, and the empty folder goes")
    func fullSetMovesAndRenames() throws {
        let (support, configuration) = try makeContainer()
        let record = defaultRecord(configuration: configuration)
        let legacy = legacyDirectory(support)
        try write(["mootx01.sqlite", "mootx01.sqlite-wal", "mootx01.sqlite-shm"], in: legacy)
        #expect(AppContainerLayoutMigration.legacyDatabaseURL(applicationSupportDirectory: support)
                == legacy.appendingPathComponent("mootx01.sqlite", isDirectory: false))
        #expect(AppContainerLayoutMigration.pending(applicationSupportDirectory: support, record: record))

        let outcome = try AppContainerLayoutMigration.run(applicationSupportDirectory: support, into: record)
        #expect(outcome == .moved(files: ["mootx01.sqlite-wal", "mootx01.sqlite-shm", "mootx01.sqlite"]))
        #expect(exists(EstateCatalogNames.database, in: record.directory))
        #expect(exists(EstateCatalogNames.databaseWAL, in: record.directory))
        #expect(exists(EstateCatalogNames.databaseSHM, in: record.directory))
        #expect(try Data(contentsOf: record.databaseURL) == Data("mootx01.sqlite".utf8), "the same bytes under the new name")
        #expect(!FileManager.default.fileExists(atPath: legacy.path), "the emptied legacy folder is removed")
        // Second run: migrated, nothing pending.
        #expect(!AppContainerLayoutMigration.pending(applicationSupportDirectory: support, record: record))
        #expect(try AppContainerLayoutMigration.run(applicationSupportDirectory: support, into: record) == .nothingToMove)
    }

    @Test("Only the files present move; a folder holding anything else stays")
    func partialSetMovesWhatExistsAndKeepsAFullFolder() throws {
        let (support, configuration) = try makeContainer()
        let record = defaultRecord(configuration: configuration)
        let legacy = legacyDirectory(support)
        try write(["mootx01.sqlite", "notes.txt"], in: legacy)
        let outcome = try AppContainerLayoutMigration.run(applicationSupportDirectory: support, into: record)
        #expect(outcome == .moved(files: ["mootx01.sqlite"]))
        #expect(!exists(EstateCatalogNames.databaseWAL, in: record.directory))
        #expect(exists("notes.txt", in: legacy), "a file the capsule does not know is left where it was")
        #expect(FileManager.default.fileExists(atPath: legacy.path))
    }

}

#endif
