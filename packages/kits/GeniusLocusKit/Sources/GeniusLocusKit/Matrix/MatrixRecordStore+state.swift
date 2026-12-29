import Foundation
import PersistenceKit
import SubstrateTypes

extension MatrixRecordStore {
    public func state(estateID: UUID) async throws -> StorageRow? {
        guard try await storage.currentSchemaVersion(for: Self.schemaDeclaration.kitID) > 0 else { return nil }
        return try await storage.rowStore.query(table: "matrix_state", where: Self.estatePredicate("matrix_state", estateID),
                                         orderBy: [], limit: 1, offset: nil).first
    }
}
