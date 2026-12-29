#if GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG

import Foundation
import PersistenceKitSchemaMigrations
import OSLog
import GeniusLocusKit

extension FlatLayoutMigration {

    static let moveOrder: [String] = [
        EstateCatalogNames.queue, EstateCatalogNames.queueWAL, EstateCatalogNames.queueSHM,
        EstateCatalogNames.vectors,
        EstateCatalogNames.drainLease,
        EstateCatalogNames.manifest, EstateCatalogNames.pid,
        EstateCatalogNames.legacyEncryptionOptOut,
        EstateCatalogNames.databaseWAL, EstateCatalogNames.databaseSHM,
        EstateCatalogNames.database,
    ]

    public static func pending(configurationDirectory: URL, fileManager: FileManager = .default) -> Bool {
        fileManager.fileExists(atPath: flatURL(EstateCatalogNames.database, in: configurationDirectory).path)
    }

    public static func pending(configurationDirectory: URL, record: EstateRecord,
                               fileManager: FileManager = .default) -> Bool {
        guard record.kind == .registered, record.name == EstateCatalog.defaultName else { return false }
        return pending(configurationDirectory: configurationDirectory, fileManager: fileManager)
    }

    public static func run(configurationDirectory: URL, into record: EstateRecord,
                           admission: SchemaUpgradeAdmission?,
                           fileManager: FileManager = .default,
                           relocateKey: (URL, URL) throws -> Bool = { try EstateOpenPosture.relocateKey(from: $0, to: $1) }
    ) throws -> Outcome {
        _ = try requireSchemaUpgradeAdmission(admission)
        guard pending(configurationDirectory: configurationDirectory, record: record, fileManager: fileManager) else {
            return .nothingToMove
        }
        let flatDatabase = flatURL(EstateCatalogNames.database, in: configurationDirectory)
        if fileManager.fileExists(atPath: record.databaseURL.path) {
            GLKLog.kit.error("flat estate at \(flatDatabase.path, privacy: .public) and catalog estate at \(record.databaseURL.path, privacy: .public) both exist; refusing")
            return .refused(flat: flatDatabase, catalog: record.databaseURL)
        }
        do {
            if try relocateKey(flatDatabase, record.databaseURL) {
                GLKLog.kit.info("estate key moved to the account of \(record.databaseURL.path, privacy: .public)")
            }
        } catch EstateOpenPosture.Error.keyConflict(let destination) {
            GLKLog.kit.error("the key held for \(destination.path, privacy: .public) cannot be shown to be this estate's; refusing")
            return .refusedKeyConflict(destination: destination)
        }
        try fileManager.createDirectory(at: record.directory, withIntermediateDirectories: true)
        var moved: [String] = []
        for name in moveOrder {
            let source = flatURL(name, in: configurationDirectory)
            guard fileManager.fileExists(atPath: source.path) else { continue }
            do {
                try fileManager.moveItem(at: source, to: record.directory.appendingPathComponent(name, isDirectory: false))
            } catch CocoaError.fileNoSuchFile {
                continue
            }
            moved.append(name)
        }
        GLKLog.kit.info("flat estate moved into \(record.directory.path, privacy: .public): \(moved.joined(separator: ", "), privacy: .public)")
        return .moved(files: moved)
    }

    static func flatURL(_ name: String, in configurationDirectory: URL) -> URL {
        configurationDirectory.appendingPathComponent(name, isDirectory: false)
    }
}

#endif
