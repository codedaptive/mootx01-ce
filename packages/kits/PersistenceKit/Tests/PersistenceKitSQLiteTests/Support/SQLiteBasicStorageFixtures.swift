import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

extension SQLiteBasicTests {
    func makeStorage() throws -> SQLiteStorage {
        let dbURL = PersistenceScratchDirectory.url("test.sqlite")
        return try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dbURL, busyTimeout: 5.0)
        ))
    }
}
