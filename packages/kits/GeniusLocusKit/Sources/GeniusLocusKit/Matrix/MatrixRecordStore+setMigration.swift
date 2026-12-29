import Foundation
import PersistenceKit
import SubstrateTypes

extension MatrixRecordStore {
    package func setMigration(estateID: UUID, phase: String, reclaimedBytes: Int64 = 0, reason: String? = nil) async throws {
        var values = try await state(estateID: estateID)?.values ?? Self.emptyState(estateID)
        values["migration_phase"] = .text(phase)
        values["reclaimed_bytes"] = .int(reclaimedBytes)
        values["reason"] = reason.map(TypedValue.text) ?? .null
        try await storage.rowStore.upsert(table: "matrix_state", values: values, conflictColumns: ["estate_id"])
    }

    static func emptyState(_ estateID: UUID) -> [String: TypedValue] {
        ["estate_id": .text(estateKey(estateID)), "active_generation": .null,
         "migration_phase": .text("complete"), "reclaimed_bytes": .int(0), "reason": .null]
    }
}
