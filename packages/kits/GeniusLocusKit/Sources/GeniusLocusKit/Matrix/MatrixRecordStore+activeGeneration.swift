import Foundation
import PersistenceKit
import SubstrateTypes

extension MatrixRecordStore {
    public func activeGeneration(estateID: UUID) async throws -> String? {
        guard let row = try await state(estateID: estateID) else { return nil }
        if case let .text(value)? = row["active_generation"] { return value }
        return nil
    }
}
