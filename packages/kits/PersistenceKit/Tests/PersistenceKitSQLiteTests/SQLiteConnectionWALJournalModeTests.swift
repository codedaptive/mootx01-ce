import PersistenceKit
@testable import PersistenceKitSQLite
import Testing

struct SQLiteConnectionWALJournalModeTests {
    @Test(arguments: [
        ("wal", true, nil),
        ("wal", false, nil),
        ("memory", false, nil),
        ("delete", true, "sqlite open: journal_mode is delete, not wal"),
        ("memory", true, "sqlite open: journal_mode is memory, not wal"),
        ("truncate", true, "sqlite open: journal_mode is truncate, not wal"),
        ("delete", false, "sqlite open: journal_mode is delete, not wal"),
    ] as [(String, Bool, String?)])
    func requireWALJournalMode(reported: String, hasFile: Bool, expectedError: String?) {
        do {
            try SQLiteConnection.requireWALJournalMode(reported: reported, hasFile: hasFile)
            #expect(expectedError == nil, "\(reported), hasFile \(hasFile): returned, expected a throw")
        } catch {
            #expect(error as? StorageError == expectedError.map { StorageError.backendError(underlying: $0) },
                    "\(reported), hasFile \(hasFile)")
        }
    }
}
