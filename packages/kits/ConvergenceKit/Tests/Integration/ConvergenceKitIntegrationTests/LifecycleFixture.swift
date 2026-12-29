import Foundation
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory

struct LifecycleFixture {
    let storage: InMemoryStorage
    let manifest: SyncManifest

    static func make(authorizer: (any OutboundSyncAuthorizing)? = nil) async throws -> LifecycleFixture {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])
        ]))
        var manifest = SyncManifest(kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "serial", tables: [
            SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: .lastWriterWinsByHLC)
        ])
        manifest.outboundAuthorizer = authorizer
        return LifecycleFixture(storage: storage, manifest: manifest)
    }

    func insert() async throws -> UUID {
        let id = UUID()
        _ = try await storage.rowStore.insert(table: "items", values: ["id": .uuid(id), "note": .text("value")])
        return id
    }
}
