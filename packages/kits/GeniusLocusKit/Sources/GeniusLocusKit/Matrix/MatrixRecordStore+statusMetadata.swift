import Foundation
import PersistenceKit
import SubstrateTypes

extension MatrixRecordStore {
    package func statusMetadata(estateID: UUID) async throws -> MatrixRefreshStatus {
        var status = MatrixRefreshStatus()
        guard let state = try await state(estateID: estateID) else { return status }
        status.migrationPhase = Self.text(state.values, "migration_phase")
        status.reclaimedBytes = Self.int(state.values, "reclaimed_bytes")
        if case let .text(generation)? = state["active_generation"] {
            status.generation = generation
            if let row = try await storage.rowStore.query(table: "matrix_generations",
                where: Self.generationPredicate("matrix_generations", estateID, generation),
                orderBy: [], limit: 1, offset: nil).first {
                status.watermark = try Self.watermark(row, prefix: "last")
            }
        }
        return status
    }
}
