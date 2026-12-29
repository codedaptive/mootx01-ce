// ExpungeFenceTests+Fixtures.swift: the suite's InMemory storage, manifest and row-note helpers.
// They are members, not file-scope functions, because other files of this target declare the same names.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

extension FederationExpungeFenceTests {
    /// InMemory storage with the `items` and `other` tables and the Federation side schema.
    func makeStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: fixtureSchema)
        try await FederationStateActor.ensureFedSyncMetaTable(storage: storage)
        return storage
    }

    /// A manifest over `tables`, optionally with an outbound authorizer.
    func manifest(
        policy: ConflictPolicy = .lastWriterWinsByHLC,
        tables: [String] = ["items"],
        authorizer: (any OutboundSyncAuthorizing)? = nil
    ) -> SyncManifest {
        var built = SyncManifest(
            kitID: "TestKit",
            schemaVersion: 1,
            zoneIdentifier: "zone-test",
            tables: tables.map { SyncedTable(name: $0, primaryKeyColumn: "id", conflictPolicy: policy) }
        )
        built.outboundAuthorizer = authorizer
        return built
    }

    /// The note of the `items` row `id`, or nil when there is no row.
    func rowNote(_ storage: any Storage, id: UUID) async throws -> String? {
        let rows = try await storage.rowStore.query(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(id))
        )
        guard case .text(let note) = rows.first?["note"] ?? .null else { return nil }
        return note
    }
}
