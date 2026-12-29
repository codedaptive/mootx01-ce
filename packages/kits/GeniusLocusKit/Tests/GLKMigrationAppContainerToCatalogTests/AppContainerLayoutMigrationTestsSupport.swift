#if GLK_MIGRATION_APP_CONTAINER_TO_CATALOG

import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import Testing

// Shared setup for the AppContainerLayoutMigrationTests suite: the scratch container, the default record,
// the legacy folder and the file writers and probes.

extension AppContainerLayoutMigrationTests {
    func makeContainer() throws -> (support: URL, configuration: URL) {
        let root = TestScratch.directory
            .appendingPathComponent("app-container-\(UUID().uuidString)", isDirectory: true)
        let support = root.appendingPathComponent("Library/Application Support", isDirectory: true)
        try FileManager.default.createDirectory(at: support, withIntermediateDirectories: true)
        return (support, support.appendingPathComponent(EstateCatalog.productIdentifier, isDirectory: true))
    }

    func defaultRecord(configuration: URL) -> EstateRecord {
        EstateRecord(
            name: EstateCatalog.defaultName,
            directory: configuration
                .appendingPathComponent(EstateCatalogNames.databasesFolder, isDirectory: true)
                .appendingPathComponent(EstateCatalog.defaultName, isDirectory: true))
    }

    func legacyDirectory(_ support: URL) -> URL {
        support.appendingPathComponent(AppContainerLayoutMigration.legacyFolder, isDirectory: true)
    }

    func write(_ names: [String], in directory: URL) throws {
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        for name in names {
            try Data(name.utf8).write(to: directory.appendingPathComponent(name, isDirectory: false))
        }
    }

    func exists(_ name: String, in directory: URL) -> Bool {
        FileManager.default.fileExists(atPath: directory.appendingPathComponent(name).path)
    }
}

#endif
