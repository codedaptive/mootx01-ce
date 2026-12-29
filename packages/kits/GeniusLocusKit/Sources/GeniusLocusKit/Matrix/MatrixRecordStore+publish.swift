import Foundation
import PersistenceKit
import SubstrateTypes

extension MatrixRecordStore {
    package func publish(estateID: UUID, generation: String, expected: String?, auditCount: Int? = nil) async throws {
        try Task.checkCancellation()
        try await storage.transaction(isolation: .serializable) { tx in
            if let auditCount, try await tx.auditLog.count() != auditCount { throw MatrixRecordError.sourceChanged }
            let state = try await tx.rowStore.query(table: "matrix_state",
                where: Self.estatePredicate("matrix_state", estateID), orderBy: [], limit: 1, offset: nil).first
            var values = state?.values ?? Self.emptyState(estateID)
            let current: String? = if case let .text(value)? = values["active_generation"] { value } else { nil }
            guard current == expected else { throw MatrixRecordError.publicationConflict }
            let metadata = try await tx.rowStore.query(table: "matrix_generations",
                where: Self.generationPredicate("matrix_generations", estateID, generation),
                orderBy: [], limit: 1, offset: nil).first
            guard let metadata, Self.text(metadata.values, "phase") == "ready" else {
                throw MatrixRecordError.corrupt("attempt to publish incomplete generation")
            }
            values["active_generation"] = .text(generation)
            try Task.checkCancellation()
            try await tx.rowStore.upsert(table: "matrix_state", values: values, conflictColumns: ["estate_id"])
            if let current, current != generation {
                try await Self.deleteGeneration(in: tx.rowStore, estateID: estateID, generation: current)
            }
        }
    }
}
