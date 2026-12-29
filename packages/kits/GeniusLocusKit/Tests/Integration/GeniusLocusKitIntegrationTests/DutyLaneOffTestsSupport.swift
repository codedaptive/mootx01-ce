import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import GeniusLocusKit

func scratchURL(prefix: String) -> URL {
    TestScratch.directory.appendingPathComponent("\(prefix)-\(UUID().uuidString).sqlite3")
}

func sqliteStorageAt(_ url: URL) throws -> any Storage {
    try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
}

func glkParams(estateName: String) -> EstateProvisionParams {
    EstateProvisionParams(estateName: estateName, kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
                          frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
}
