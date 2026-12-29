import CorpusKit
import PersistenceKit

extension CorpusSchemaGate {
    static func refusePostgresCorpusUpgrade(
        storage: any Storage, declarations: [SchemaDeclaration], formerKitIDs: [FormerKitID]
    ) async throws {
        guard case .postgresql = storage.configuration.backend else { return }
        if let below = try await belowCurrent(
            declarations: declarations, formerKitIDs: formerKitIDs,
            version: { try await ledgerVersion(storage, $0) }
        ) {
            throw CorpusKitError.storeUnavailable(below.reason + ": Corpus migrate does not upgrade a PostgreSQL estate")
        }
    }
}
