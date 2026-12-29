#if GLK_MIGRATION_APP_CONTAINER_TO_CATALOG

import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import Testing

// AppContainerLayoutMigrationTests: refusal when both layouts hold a database, non-default and transient
// records left alone, the key hook running before the database moves, and an interrupted move resuming.

extension AppContainerLayoutMigrationTests {

    @Test("Both layouts holding a database is refused and nothing is touched")
    func bothPresentRefuses() throws {
        let (support, configuration) = try makeContainer()
        let record = defaultRecord(configuration: configuration)
        let legacy = legacyDirectory(support)
        try write(["mootx01.sqlite", "mootx01.sqlite-wal"], in: legacy)
        try write([EstateCatalogNames.database], in: record.directory)
        var hookCalls = 0
        let outcome = try AppContainerLayoutMigration.run(applicationSupportDirectory: support, into: record) { _, _ in
            hookCalls += 1; return true
        }
        #expect(outcome == .refused(
            legacy: legacy.appendingPathComponent("mootx01.sqlite", isDirectory: false),
            catalog: record.databaseURL))
        #expect(hookCalls == 0, "a refusal never touches the key")
        #expect(exists("mootx01.sqlite", in: legacy))
        #expect(exists("mootx01.sqlite-wal", in: legacy))
        #expect(!exists(EstateCatalogNames.databaseWAL, in: record.directory))
        #expect(AppContainerLayoutMigration.pending(applicationSupportDirectory: support, record: record))
    }

    @Test("A non-default or transient record is never the target of the legacy estate")
    func otherRecordsAreLeftAlone() throws {
        let (support, configuration) = try makeContainer()
        let legacy = legacyDirectory(support)
        try write(["mootx01.sqlite"], in: legacy)
        let named = EstateRecord(name: "research", directory: configuration.appendingPathComponent("databases/research"))
        let transient = EstateRecord(name: EstateCatalog.defaultName,
                                     directory: configuration.appendingPathComponent("elsewhere/default"),
                                     kind: .transient)
        for record in [named, transient] {
            #expect(!AppContainerLayoutMigration.pending(applicationSupportDirectory: support, record: record))
            #expect(try AppContainerLayoutMigration.run(applicationSupportDirectory: support, into: record) == .nothingToMove)
        }
        #expect(exists("mootx01.sqlite", in: legacy))
    }

    @Test("The key moves to the new path's account before the database does; a hook failure moves no file")
    func keyRelocatesBeforeTheDatabaseMoves() throws {
        let (support, configuration) = try makeContainer()
        let record = defaultRecord(configuration: configuration)
        let legacy = legacyDirectory(support)
        try write(["mootx01.sqlite", "mootx01.sqlite-wal"], in: legacy)
        var calls: [(from: URL, to: URL, databaseStillLegacy: Bool)] = []
        let outcome = try AppContainerLayoutMigration.run(applicationSupportDirectory: support, into: record) { from, to in
            calls.append((from, to, self.exists("mootx01.sqlite", in: legacy)))
            return true
        }
        guard case .moved = outcome else { Issue.record("expected .moved, got \(outcome)"); return }
        #expect(calls.count == 1)
        #expect(calls.first?.from == legacy.appendingPathComponent("mootx01.sqlite", isDirectory: false))
        #expect(calls.first?.to == record.databaseURL)
        #expect(calls.first?.databaseStillLegacy == true, "the key must be in place before the file leaves")

        let (support2, configuration2) = try makeContainer()
        let record2 = defaultRecord(configuration: configuration2)
        let legacy2 = legacyDirectory(support2)
        try write(["mootx01.sqlite", "mootx01.sqlite-wal"], in: legacy2)
        struct KeyFailure: Error {}
        #expect(throws: KeyFailure.self) {
            try AppContainerLayoutMigration.run(applicationSupportDirectory: support2, into: record2) { _, _ in throw KeyFailure() }
        }
        #expect(!FileManager.default.fileExists(atPath: record2.directory.path))
        #expect(exists("mootx01.sqlite", in: legacy2))
        #expect(exists("mootx01.sqlite-wal", in: legacy2))
        #expect(!exists(EstateCatalogNames.databaseWAL, in: record2.directory))
    }

    @Test("An interrupted move resumes: sidecars already across are skipped, the database completes it")
    func interruptedMoveResumes() throws {
        let (support, configuration) = try makeContainer()
        let record = defaultRecord(configuration: configuration)
        let legacy = legacyDirectory(support)
        // The crash landed after the WAL moved but before the main database did.
        try write(["mootx01.sqlite", "mootx01.sqlite-shm"], in: legacy)
        try write([EstateCatalogNames.databaseWAL], in: record.directory)
        #expect(AppContainerLayoutMigration.pending(applicationSupportDirectory: support, record: record))
        let outcome = try AppContainerLayoutMigration.run(applicationSupportDirectory: support, into: record)
        #expect(outcome == .moved(files: ["mootx01.sqlite-shm", "mootx01.sqlite"]))
        for name in [EstateCatalogNames.database, EstateCatalogNames.databaseWAL, EstateCatalogNames.databaseSHM] {
            #expect(exists(name, in: record.directory), "\(name) at destination")
        }
        #expect(!FileManager.default.fileExists(atPath: legacy.path))
    }
}

#endif
