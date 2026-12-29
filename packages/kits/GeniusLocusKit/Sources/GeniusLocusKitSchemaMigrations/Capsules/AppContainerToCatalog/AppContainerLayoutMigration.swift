#if GLK_MIGRATION_APP_CONTAINER_TO_CATALOG
// App-container layout → catalog-layout migration capsule.
//
// Apple app builds that predate the estate catalog (macOS and iOS) keep their
// one estate at `<Application Support>/mootx01/mootx01.sqlite` inside the app's
// container, a path the app computes itself. The estate catalog places the same
// estate at `<configuration>/databases/default/estate.sqlite`, where the
// configuration directory is computed from the same container home. Without
// this capsule, the first catalog open creates an empty default estate and the
// user's memory appears to vanish. The app runs this before its first open of
// the registered default record.
//
// What the capsule does:
//   1. Looks for the legacy database at `<Application Support>/mootx01/
//      mootx01.sqlite`. Absent means nothing to do: a fresh install, or an
//      app already migrated.
//   2. Refuses when the legacy database AND the record's database both
//      exist. Two estates claiming the default slot is the user's decision,
//      never a guess; nothing is touched.
//   3. Otherwise moves the estate's Keychain key to the account of the new
//      database path (`EstateOpenPosture.relocateKey`): the key is looked up
//      by a hash of the file's path, so an encrypted estate moved without
//      its key would fail closed on its next open. The key goes first so an
//      interrupted run resumes with the key already in place. When a
//      different key is held for the new path, this step refuses by throwing,
//      before any directory or file is touched; equal keys go on.
//   4. Then renames the legacy files into the record's directory under the
//      catalog's names: `mootx01.sqlite-wal` → `estate.sqlite-wal`,
//      `mootx01.sqlite-shm` → `estate.sqlite-shm`, and the main database
//      LAST (`mootx01.sqlite` → `estate.sqlite`). Same volume, so each
//      rename is atomic and no bytes are copied. The legacy layout has no
//      queue or vector sidecar, so these three files are the whole estate.
//   5. Removes the legacy `mootx01` folder if it is now empty. Best effort;
//      a folder holding anything else is left alone.
//
// Why the main database moves last: a crash mid-move leaves the legacy
// database in place with its sidecars already across. The next run sees the
// legacy database present and the record's database absent, so it resumes,
// skipping every sidecar that is not at the source, and finishes with the
// database.

import Foundation
import MootProductIdentity
import GeniusLocusKit
import OSLog

/// Moves a pre-catalog Apple app estate into its catalog record's directory.
public enum AppContainerLayoutMigration {

    private static let logger = Logger(
        subsystem: MootProductIdentity.Logging.subsystem, category: "GLKMigrationAppContainerToCatalog")

    /// The folder the pre-catalog app created under Application Support, and
    /// the file names it used. Spelled here and nowhere else in the product.
    public static let legacyFolder = "mootx01"
    public static let legacyDatabase = "mootx01.sqlite"
    static let legacyDatabaseWAL = "mootx01.sqlite-wal"
    static let legacyDatabaseSHM = "mootx01.sqlite-shm"

    /// Legacy name → catalog name, in move order: sidecars first, the main
    /// database last (see the file comment for why).
    static let moveOrder: [(legacy: String, catalog: String)] = [
        (legacyDatabaseWAL, EstateCatalogNames.databaseWAL),
        (legacyDatabaseSHM, EstateCatalogNames.databaseSHM),
        (legacyDatabase, EstateCatalogNames.database),
    ]

    /// `<applicationSupportDirectory>/mootx01/mootx01.sqlite`.
    public static func legacyDatabaseURL(applicationSupportDirectory: URL) -> URL {
        legacyDirectory(applicationSupportDirectory).appendingPathComponent(legacyDatabase, isDirectory: false)
    }

    /// True when a legacy database sits in the container and `record` is the
    /// registered default estate: the capsule has work, or a refusal, ahead.
    public static func pending(applicationSupportDirectory: URL, record: EstateRecord,
                               fileManager: FileManager = .default) -> Bool {
        guard record.kind == .registered, record.name == EstateCatalog.defaultName else { return false }
        return fileManager.fileExists(atPath: legacyDatabaseURL(applicationSupportDirectory: applicationSupportDirectory).path)
    }

    package static func run(applicationSupportDirectory: URL, into record: EstateRecord,
                           fileManager: FileManager = .default,
                           relocateKey: (URL, URL) throws -> Bool = { try EstateOpenPosture.relocateKey(from: $0, to: $1) }
    ) throws -> Outcome {
        guard pending(applicationSupportDirectory: applicationSupportDirectory, record: record, fileManager: fileManager) else {
            return .nothingToMove
        }
        let legacy = legacyDirectory(applicationSupportDirectory)
        let legacyDatabaseURL = legacy.appendingPathComponent(legacyDatabase, isDirectory: false)
        if fileManager.fileExists(atPath: record.databaseURL.path) {
            logger.error("legacy app estate at \(legacyDatabaseURL.path, privacy: .public) and catalog estate at \(record.databaseURL.path, privacy: .public) both exist; refusing")
            return .refused(legacy: legacyDatabaseURL, catalog: record.databaseURL)
        }
        if try relocateKey(legacyDatabaseURL, record.databaseURL) {
            logger.info("estate key moved to the account of \(record.databaseURL.path, privacy: .public)")
        }
        try fileManager.createDirectory(at: record.directory, withIntermediateDirectories: true)
        var moved: [String] = []
        for step in moveOrder {
            let source = legacy.appendingPathComponent(step.legacy, isDirectory: false)
            guard fileManager.fileExists(atPath: source.path) else { continue }
            try fileManager.moveItem(at: source, to: record.directory.appendingPathComponent(step.catalog, isDirectory: false))
            moved.append(step.legacy)
        }
        // Remove the legacy folder only when empty, so a file this capsule does
        // not know about is never deleted.
        if let remaining = try? fileManager.contentsOfDirectory(atPath: legacy.path), remaining.isEmpty {
            try? fileManager.removeItem(at: legacy)
        }
        logger.info("legacy app estate moved into \(record.directory.path, privacy: .public): \(moved.joined(separator: ", "), privacy: .public)")
        return .moved(files: moved)
    }

    private static func legacyDirectory(_ applicationSupportDirectory: URL) -> URL {
        applicationSupportDirectory.appendingPathComponent(legacyFolder, isDirectory: true)
    }
}
#endif
