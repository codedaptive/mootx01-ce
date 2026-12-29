import Foundation
import PersistenceKit
import SubstrateTypes

extension MatrixRecordStore {
    /// Removes every generation that is neither in `generations` nor active,
    /// set-based, one serializable transaction per generation; the active one
    /// is never removed. The generation `publish` replaces is deleted in the
    /// publishing transaction: the preceding generation stays readable until
    /// publish and is gone after it. Abandoned staging waits for this prune.
    package func prune(estateID: UUID, keeping generations: Set<String>) async throws {
        let metadata = try await storage.rowStore.query(table: "matrix_generations",
            where: Self.estatePredicate("matrix_generations", estateID), orderBy: [], limit: nil, offset: nil)
        for generationRow in metadata {
            let generation = Self.text(generationRow.values, "generation")
            if generations.contains(generation) { continue }
            try Task.checkCancellation()
            try await storage.transaction(isolation: .serializable) { tx in
                let state = try await tx.rowStore.query(table: "matrix_state", where: Self.estatePredicate("matrix_state", estateID), orderBy: [], limit: 1, offset: nil).first
                if state?["active_generation"] == .text(generation) { return }
                try await Self.deleteGeneration(in: tx.rowStore, estateID: estateID, generation: generation)
            }
        }
    }
}
