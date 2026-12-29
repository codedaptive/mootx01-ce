import PersistenceKit
@testable import PersistenceKitSQLite
import Testing

struct SQLiteConnectionSynchronousTests {

    @Test(arguments: [
        (SQLiteSynchronous.normal, Int64(1), String?.none),
        (.normal, 2, "sqlite open: synchronous is 2, not 1"),
        (.full, 2, nil),
        (.full, 1, "sqlite open: synchronous is 1, not 2"),
        (.full, 0, "sqlite open: synchronous is 0, not 2"),
    ])
    func checkSynchronous(level: SQLiteSynchronous, readBack: Int64, error: String?) {
        do {
            try SQLiteConnection.checkSynchronous(level, readBack: readBack)
            #expect(error == nil)
        } catch StorageError.backendError(let underlying) {
            #expect(underlying == error)
        } catch {
            Issue.record("unexpected error \(error)")
        }
    }
}
