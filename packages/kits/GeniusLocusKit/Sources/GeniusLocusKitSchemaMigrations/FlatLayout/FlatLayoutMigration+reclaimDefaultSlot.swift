#if GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG

import Foundation
import PersistenceKitSchemaMigrations
import OSLog
import GeniusLocusKit

extension FlatLayoutMigration {

    /// Free the default slot of a catalog estate that holds only seeded content,
    /// then move the flat estate into it. Refuses without `admission`.
    ///
    /// With no flat estate pending for `record`, or no catalog database, this is
    /// `run`, its outcome in `.moved`. Otherwise `proveSeededOnly` decides, and a
    /// refusal changes nothing. On a proof the catalog estate's files are removed,
    /// then its key is disposed; a disposal failure throws before the move, with
    /// those files already removed. A key conflict from `run` comes back in `.moved`.
    ///
    /// `disposeKey` returns its failures and defaults to `EstateOpenPosture.disposeKey`.
    public static func reclaimDefaultSlot(configurationDirectory: URL, record: EstateRecord,
                                          admission: SchemaUpgradeAdmission?,
                                          ownerIdentifier: String,
                                          now: Date,
                                          fileManager: FileManager = .default,
                                          relocateKey: (URL, URL) throws -> Bool = { try EstateOpenPosture.relocateKey(from: $0, to: $1) },
                                          disposeKey: (URL) -> [any Error] = { EstateOpenPosture.disposeKey(databaseURL: $0) }
    ) async throws -> ReclaimOutcome {
        _ = try requireSchemaUpgradeAdmission(admission)
        guard pending(configurationDirectory: configurationDirectory, record: record, fileManager: fileManager),
              fileManager.fileExists(atPath: record.databaseURL.path) else {
            return .moved(try run(configurationDirectory: configurationDirectory, into: record, admission: admission,
                                  fileManager: fileManager, relocateKey: relocateKey))
        }
        let flatDatabase = flatURL(EstateCatalogNames.database, in: configurationDirectory)
        if case .refused(let refusal) = await proveSeededOnly(record: record, ownerIdentifier: ownerIdentifier, now: now) {
            GLKLog.kit.error("catalog estate at \(record.databaseURL.path, privacy: .public) not retired: \(refusal.description, privacy: .public)")
            return .refused(flat: flatDatabase, catalog: record.databaseURL, reason: refusal)
        }
        var retired: [String] = []
        for url in record.ownedFileURLs + [record.legacyEncryptionOptOutURL]
        where fileManager.fileExists(atPath: url.path) {
            try fileManager.removeItem(at: url)
            retired.append(url.lastPathComponent)
        }
        let disposalFailures = disposeKey(record.databaseURL)
        for failure in disposalFailures {
            GLKLog.kit.error("catalog estate retired but its key could not be removed: \(errorText(failure), privacy: .public)")
        }
        if let failure = disposalFailures.first { throw failure }
        GLKLog.kit.info("catalog estate at \(record.directory.path, privacy: .public) held only seeded charters; retired \(retired.joined(separator: ", "), privacy: .public)")
        let outcome = try run(configurationDirectory: configurationDirectory, into: record, admission: admission,
                              fileManager: fileManager, relocateKey: relocateKey)
        switch outcome {
        case .moved(let files):
            return .reclaimed(retired: retired, moved: files)
        case .nothingToMove, .refused:
            return .moved(.nothingToMove)
        case .refusedKeyConflict:
            return .moved(outcome)
        }
    }
}

#endif
