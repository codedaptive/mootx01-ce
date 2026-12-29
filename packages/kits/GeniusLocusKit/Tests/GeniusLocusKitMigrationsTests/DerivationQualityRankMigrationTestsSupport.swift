import Foundation
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing

// Shared setup for the DerivationQualityRankMigrationTests suite: the historical format-stamped
// estate with one pre-rank result, and the reader for that result's row.

extension DerivationQualityRankMigrationTests {
    func historical(_ url: URL, stamp: EstateFormatVersion) async throws -> SQLiteStorage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5)))
        try await openHistoricalLayout(GeniusLocusKitSchema.preQualityRankEstateSchemaDeclaration,
                                       locusVersion: LocusKitSchema.version, on: storage)
        try await EstateFormatStore(storage: storage).stamp(stamp, now: now)
        _ = try await storage.rowStore.insert(table: "derivation_results", values: [
            "id": .text("legacy"), "result_digest": .text("digest"), "work_key_digest": .text("work"),
            "source_id": .text("source"), "task_id": .text("fact-extraction"), "quality_profile_id": .text("profile"),
            "outcome": .text("completeEmpty"), "created_at": .int(1), "envelope": .blob(Data("{}".utf8))])
        return storage
    }

    func legacy(_ storage: any Storage) async throws -> StorageRow {
        try #require(try await storage.rowStore.query(table: "derivation_results",
            where: .eq(Column(table: "derivation_results", name: "id"), .text("legacy")),
            orderBy: [], limit: 1, offset: nil).first)
    }
}
