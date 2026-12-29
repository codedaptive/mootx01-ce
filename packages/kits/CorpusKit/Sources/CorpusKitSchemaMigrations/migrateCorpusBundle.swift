import CorpusKit
import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations
import SubstrateTypes

extension BundleStore {
    private static let chunkUpgradeSchema: SchemaDeclaration = {
        let schema = schemaDeclaration
        let additions: [SchemaOperation] = stampColumns.map { column in
            .addColumn(table: hlcIndex.table, column: ColumnDeclaration(
                name: column.name, type: column.type, nullable: column.nullable,
                defaultValue: .int(0), role: column.role))
        }
        let upgrade = Migration(fromVersion: 3, toVersion: 5, operations: additions + [
            .rebuildTable(name: hlcIndex.table), .dropIndex(name: hlcIndex.name), .addIndex(hlcIndex)
        ])
        return SchemaDeclaration(
            kitID: schema.kitID, version: schema.version, tables: schema.tables, indices: schema.indices,
            migrations: schema.migrations + [upgrade])
    }()

    static func migrateCorpusBundle(
        _ storage: any Storage, version: Int, admission: SchemaUpgradeAdmission, now: Date
    ) async throws {
        let schema = BundleStore.schemaDeclaration
        guard version > 0, version < schema.version else { return }
        guard version == 3, try await storage.tableExists("chunks") else {
            try await migrateSchema(of: storage, to: schema, admission: admission)
            return
        }
        try await storage.transaction(isolation: .serializable) { transaction in
            try await migrateSchema(of: storage, to: chunkUpgradeSchema, admission: admission)
            try await fillChunkStamps(transaction.rowStore, now: now)
        }
    }

    private struct StampUpdateMismatch: Error, CustomStringConvertible {
        let id: UUID
        let affected: Int
        var description: String { "chunk \(id): the stamp update changed \(affected) rows, expected 1" }
    }

    private static func fillChunkStamps(_ store: any RowStore, now: Date) async throws {
        let key = Column(table: "chunks", name: "id")
        let pageSize = 512
        var offset = 0
        while true {
            let rows = try await store.query(
                table: "chunks", where: nil, orderBy: [OrderClause(column: key, direction: .ascending)],
                limit: pageSize, offset: offset, columns: ["id", "hlc", "created_at"])
            for row in rows {
                guard case .uuid(let id) = row["id"] else {
                    throw StorageError.corruptStoredValue(table: "chunks", column: "id", storedText: "expected a UUID")
                }
                guard case .hlc(let hlc) = row["hlc"] else {
                    throw StorageError.corruptStoredValue(table: "chunks", column: "hlc", storedText: "expected a packed HLC")
                }
                guard case .timestamp(let createdAt) = row["created_at"] else {
                    throw StorageError.corruptStoredValue(
                        table: "chunks", column: "created_at", storedText: "expected a timestamp")
                }
                let stamp = BundleStore.deriveChunkHLC(packed: hlc.packed, createdAt: createdAt, now: now)
                let affected = try await store.update(table: "chunks", values: [
                    "physical_time": .int(stamp.physicalTime),
                    "logical_count": .int(Int64(stamp.logicalCount)),
                    "node_id": .int(Int64(stamp.nodeID))
                ], where: .eq(key, .uuid(id)))
                guard affected == 1 else { throw StampUpdateMismatch(id: id, affected: affected) }
            }
            guard rows.count == pageSize else { return }
            offset += rows.count
        }
    }
}
