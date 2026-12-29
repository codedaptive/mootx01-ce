import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SQLCipher

public func makePlaintextSQLiteStorage(_ url: URL) throws -> SQLiteStorage {
    try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: url, busyTimeout: 5.0)))
}
