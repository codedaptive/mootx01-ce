import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations

enum GLKUpgradePending {
    static let table = "glk_upgrade_pending"
    static let schema = SchemaDeclaration(
        kitID: "GLKUpgradePending", version: 1,
        tables: [TableDeclaration(name: table, columns: [
            .text("step", nullable: false), .text("marked_at", nullable: false)
        ], primaryKey: ["step"])])

    static func record(
        storage: any Storage, admission: SchemaUpgradeAdmission?, step: String, now: Date
    ) async throws {
        try await migrateSchema(of: storage, to: schema, admission: admission)
        _ = try await storage.rowStore.upsert(table: table, values: [
            "step": .text(step), "marked_at": .text(now.ISO8601Format())
        ], conflictColumns: ["step"])
    }
}
