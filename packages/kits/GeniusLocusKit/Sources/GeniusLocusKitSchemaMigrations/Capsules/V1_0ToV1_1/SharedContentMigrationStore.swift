#if GLK_MIGRATION_V1_0_TO_V1_1
// SharedContentMigrationStore.swift

import CorpusKit
import CorpusKitProviders
import Foundation
import MootProductIdentity
import GeniusLocusKit
import LocusKit
import OSLog
import PersistenceKit
import SynapseKit

/// Store for the migration record. Its table is deliberately OUTSIDE every
/// composite/profile declaration — migration bookkeeping must survive the
/// replacement of the tables it describes.
public actor SharedContentMigrationStore {

    public static let schemaDeclaration = SchemaDeclaration(
        kitID: "GLKSharedContentMigration",
        version: 1,
        tables: [
            TableDeclaration(
                name: "glk_shared_content_migration",
                columns: [
                    .text("id", nullable: false),
                    .text("state", nullable: false),
                    .json("record", nullable: false),
                    .timestamp("updated_at", nullable: false)
                ],
                primaryKey: ["id"]
            )
        ]
    )

    private static let singletonID = "shared-content-1.1"
    private let storage: any Storage

    public init(storage: any Storage) {
        self.storage = storage
    }

    public func load() async throws -> SharedContentMigrationRecord? {
        let rows = try await storage.rowStore.query(
            table: "glk_shared_content_migration",
            where: .eq(Column(table: "glk_shared_content_migration", name: "id"),
                       .text(Self.singletonID)),
            orderBy: [], limit: 1, offset: nil)
        // Primitive tolerance (the BasisStore discipline): the SQLite
        // backend may hand a JSON column back as .json, .blob, or .text.
        guard let row = rows.first else { return nil }
        let data: Data
        switch row["record"] ?? .null {
        case .json(let d): data = d
        case .blob(let d): data = d
        case .text(let t): data = Data(t.utf8)
        default:
            throw SharedContentMigrationError.storageFailure(
                state: .discovered, reason: "migration record payload is missing or malformed")
        }
        return try JSONDecoder().decode(SharedContentMigrationRecord.self, from: data)
    }

    package func save(_ record: SharedContentMigrationRecord, now: Date) async throws {
        _ = try await storage.rowStore.upsert(
            table: "glk_shared_content_migration",
            values: [
                "id": .text(Self.singletonID),
                "state": .text(record.state.rawValue),
                "record": .json(try JSONEncoder().encode(record)),
                "updated_at": .timestamp(now)
            ],
            conflictColumns: ["id"])
    }
}
#endif
