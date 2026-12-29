import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
import LocusKit

extension EstateFormatStepTests {
    struct ObservedState: Equatable {
        let tables: [String: [[String: TypedValue]]]
        let ledger: [String: SchemaLedgerVersion]
        let kitVersions: [String: Int]
        let schemaVersion: Int
        let auditEvents: [String]
        let blobs: [Blob]
        let stats: StorageStats
    }

    struct Blob: Equatable {
        let key: BlobKey
        let bytes: Data?
    }

    static func observedState(of storage: InMemoryStorage) async throws -> ObservedState {
        let schemas = [
            LocusKitSchema.schema,
            FactCanonicalValueStore.schemaDeclaration,
            FactDerivationBindingStore.schemaDeclaration,
        ]
        var tableKeys = schemas.flatMap(\.tables).map { ($0.name, $0.primaryKey) }
        tableKeys.append(("glk_estate_format", ["id"]))
        var tables: [String: [[String: TypedValue]]] = [:]
        for (name, primaryKey) in tableKeys {
            guard try await storage.tableExists(name) else { continue }
            tables[name] = try await storage.rowStore.query(
                table: name, where: nil,
                orderBy: primaryKey.map { OrderClause(column: Column(table: name, name: $0)) },
                limit: nil, offset: nil).map(\.values)
        }
        let stats = await storage.stats(now: Date(timeIntervalSince1970: 0))
        let observedRows = tables.values.reduce(0) { $0 + $1.count }
        try #require(observedRows == stats.rowCount, "The snapshot must cover every stored row")

        var ledger: [String: SchemaLedgerVersion] = [:]
        var kitVersions: [String: Int] = [:]
        for kitID in schemas.map(\.kitID) + ["GLKEstateFormat"] {
            ledger[kitID] = try await storage.schemaLedgerVersion(for: kitID)
            kitVersions[kitID] = try await storage.currentSchemaVersion(for: kitID)
        }

        let pageSize = 100
        var page = try await storage.auditLog.iterate(after: nil, rowID: nil, limit: pageSize)
        var auditEvents = page.map { String(describing: $0) }
        while page.count == pageSize, let last = page.last {
            page = try await storage.auditLog.iterate(after: last.hlc, rowID: nil, limit: pageSize)
            auditEvents.append(contentsOf: page.map { String(describing: $0) })
        }
        try #require(auditEvents.count == (try await storage.auditLog.count()), "The snapshot must cover every audit event")

        var blobs: [Blob] = []
        for key in try await storage.blobStore.listKeys().sorted() {
            blobs.append(Blob(key: key, bytes: try await storage.blobStore.get(key: key)))
        }
        return ObservedState(
            tables: tables, ledger: ledger, kitVersions: kitVersions,
            schemaVersion: try await storage.currentSchemaVersion(),
            auditEvents: auditEvents, blobs: blobs, stats: stats)
    }
}
