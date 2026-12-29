import PersistenceKitSQLiteTestSupport
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

@Suite(.persistenceScratchDirectory)
struct DatabaseHasUserTablesSQLiteTests {
    enum State: Sendable { case fresh, opened, rawTable }

    @Test(arguments: [(State.fresh, false), (.opened, true), (.rawTable, true)])
    func detectsTables(state: State, expected: Bool) async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        if state == .rawTable {
            try hasNoTablesRawExec("CREATE TABLE raw_empty (id INTEGER PRIMARY KEY)", at: url)
        }
        let storage: any Storage = try makePlaintextSQLiteStorage(url)
        if state == .opened {
            try await storage.open(schema: hasNoTablesTxSchema())
        }
        #expect(try await storage.databaseHasUserTables() == expected)
        await storage.close()
    }
}
