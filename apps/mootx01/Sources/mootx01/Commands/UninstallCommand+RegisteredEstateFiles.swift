import Foundation
import GeniusLocusKit
import MootInstallerCore

extension UninstallCommand {
    static func registeredEstateFiles(of record: EstateRecord) -> [URL] {
        let aside = EstateEncryptionMigrator.preEncryptionAsideFiles(for: record.databaseURL.path)
            .map { [$0.aside, $0.wal, $0.shm].map { URL(fileURLWithPath: $0) } } ?? []
        return record.ownedFileURLs + [
            record.legacyEncryptionOptOutURL,
            record.directory.appendingPathComponent(EstateEncryptionMigrator.installKeyFileName),
        ] + aside
    }
}
