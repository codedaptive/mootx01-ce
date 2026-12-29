import Foundation
import PersistenceKit
import PersistenceKitSQLite

// `makeScratchStorage` gives the real persistent backend (on-disk SQLite).
// InMemoryStorage keeps the inserted semantic TypedValues (.uuid/.hlc/.timestamp)
// on read, while SQLite returns the primitive forms (.text/.int) that production
// reads, so a test that reads stored forms uses this. Tests that need a
// non-SQLite estate (the serial import body, the InvertedIndexStore backend
// matrix) build an InMemoryStorage themselves. One SQLite file per call, inside
// the test case's scratch directory, so it is removed when the test case ends.
public func makeScratchStorage() throws -> SQLiteStorage {
    let url = TestScratch.directory
        .appendingPathComponent("corpuskit-test-\(UUID().uuidString).sqlite3")
    return try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: url, busyTimeout: 5.0)))
}
