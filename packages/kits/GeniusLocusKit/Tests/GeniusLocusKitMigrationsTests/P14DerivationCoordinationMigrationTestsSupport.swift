import Foundation
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory
import PersistenceKitTestSupport
import Testing

// Shared setup for the P14DerivationCoordinationMigrationTests suite: the historical 1.13 SQLite
// and InMemory layouts, the legacy fact and binding seeds and the fact-row reader.

extension P14DerivationCoordinationMigrationTests {
    func historical(_ url: URL) async throws -> SQLiteStorage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5)))
        // No Estate.create/current opener: this must be an actual old layout.
        let old = GeniusLocusKitSchema.preP14EstateSchemaDeclaration
        let locus = LocusKitSchema.schema
        let names = Set(locus.tables.map(\.name))
        try await storage.open(schema: SchemaDeclaration(kitID: locus.kitID, version: 20,
            tables: old.tables.filter { names.contains($0.name) }, indices: locus.indices))
        let owned = names.union(EstateFormatStore.schemaDeclaration.tables.map(\.name))
        try await storage.open(schema: SchemaDeclaration(kitID: old.kitID, version: old.version,
            tables: old.tables.filter { !owned.contains($0.name) }, indices: old.indices.filter { !owned.contains($0.table) }))
        try await EstateFormatStore(storage: storage).stamp(.v1_13, now: now)
        return storage
    }

    func historicalInMemory(compositeVersion: Int, locusVersion: Int = 20) async throws -> InMemoryStorage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let old = GeniusLocusKitSchema.preP14EstateSchemaDeclaration
        let locus = LocusKitSchema.schema
        let names = Set(locus.tables.map(\.name))
        try await storage.open(schema: SchemaDeclaration(kitID: locus.kitID, version: locusVersion,
            tables: old.tables.filter { names.contains($0.name) }, indices: locus.indices))
        let owned = names.union(EstateFormatStore.schemaDeclaration.tables.map(\.name))
        try await storage.open(schema: SchemaDeclaration(kitID: old.kitID, version: compositeVersion,
            tables: old.tables.filter { !owned.contains($0.name) }, indices: old.indices.filter { !owned.contains($0.table) }))
        try await EstateFormatStore(storage: storage).stamp(.v1_13, now: now)
        return storage
    }

    func fact(_ id: String, source: String, storage: any Storage) async throws {
        let table = try #require(GeniusLocusKitSchema.preP14EstateSchemaDeclaration.tables.first { $0.name == "kg_facts" })
        var values: [String: TypedValue] = [:]
        for column in table.columns {
            if column.nullable { values[column.name] = .null }
            else if let value = column.defaultValue { values[column.name] = value }
            else {
                switch column.type {
                case .text: values[column.name] = .text("")
                case .int: values[column.name] = .int(0)
                case .bitmap: values[column.name] = .bitmap(0)
                case .timestamp: values[column.name] = .timestamp(now)
                case .float: values[column.name] = .float(0)
                default: throw StorageError.invalidQuery(detail: "unexpected required historical fact field")
                }
            }
        }
        for (key, value) in ["id": id, "subject": "kept", "predicate": "is", "object": "unchanged",
                             "sourceDrawerID": source, "sourceDigest": "source-digest"] {
            values[key] = .text(value)
        }
        _ = try await storage.rowStore.insert(table: "kg_facts", values: values)
    }

    func bind(_ id: String, source: String, storage: any Storage) async throws -> String {
        let revision = SourceRevision(estateID: "estate", sourceID: source,
            contentDigest: "source-digest", contextRevision: "content-kind:0")
        let work = WorkKey(sourceRevision: revision, taskID: "facts", semanticRecipeID: "recipe",
            catalogID: "catalog", targetPolicyRevision: "policy")
        let result = try DerivationResult(workKey: work, producerDeviceID: "device", packageID: "package",
            providerRecipeID: "provider", qualityProfileID: "quality", outcome: .completeEmpty,
            coverage: .init(requestedShapeIDs: ["shape"], coveredRangesByShape: [:], complete: true),
            artifactRefs: [], createdAt: 1)
        try await DerivationStore(storage: storage).stage(result)
        _ = try await storage.rowStore.insert(table: "fact_derivation_bindings", values: [
            "id": .text(id), "result_id": .text(result.resultID),
            "source_revision_digest": .text(try revision.digest()),
            "work_key_digest": .text(try work.digest()), "content_kind": .int(0)])
        return result.resultID
    }

    func row(_ id: String, _ storage: any Storage) async throws -> StorageRow {
        try #require(try await storage.rowStore.query(table: "kg_facts",
            where: .eq(Column(table: "kg_facts", name: "id"), .text(id)),
            orderBy: [], limit: 1, offset: nil).first)
    }
}
