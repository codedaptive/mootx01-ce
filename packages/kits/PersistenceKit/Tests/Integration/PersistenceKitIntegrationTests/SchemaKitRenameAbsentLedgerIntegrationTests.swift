import PersistenceKit
import PersistenceKitPostgreSQLTestSupport
import PersistenceKitTestSupport
import Testing

@Suite(.persistenceScratchDirectory)
struct SchemaKitRenameAbsentLedgerIntegrationTests {
    @Test(.freshPostgreSQLDatabase, arguments: [
        (AbsentLedgerBackend.sqlite, ["table:items"]),
        (.postgresql, ["moot.items"]),
    ])
    func renameOnAbsentLedgerReturnsNoRow(backend: AbsentLedgerBackend, tables: [String]) async throws {
        let store = try await backend.makeStoreWithOneUserTable()
        #expect(try await store.storage.renameSchemaKit(from: "OldKit", to: "NewKit") == .noRow)
        #expect(try await store.readRaw(backend.tablesSQL) == tables)
        #expect(try await store.readRaw(backend.itemIDsSQL) == ["1"])
        await store.storage.close()
    }
}
