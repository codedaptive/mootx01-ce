import Foundation
import PersistenceKit
import SubstrateTypes

extension MatrixRecordStore {
    /// Derived generations only. Calibration is not disposable matrix cache.
    public func invalidate(estateID: UUID) async throws {
        _ = try await storage.rowStore.update(table: "matrix_state", values: ["active_generation": .null], where: Self.estatePredicate("matrix_state", estateID))
    }
}
