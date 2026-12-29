#if GLK_MIGRATION_V1_0_TO_V1_1
// GeniusLocusKit+sharedContentMigrationIsParked.swift

import CorpusKit
import CorpusKitProviders
import Foundation
import MootProductIdentity
import GeniusLocusKit
import LocusKit
import OSLog
import PersistenceKit
import SynapseKit

public extension GeniusLocusKit {
    /// Whether the migration is currently parked (circuit breaker tripped).
    /// Returns false when no record exists or when the migration is not parked.
    func sharedContentMigrationIsParked(handle: EstateHandle) async -> Bool {
        guard let storage = try? migrationStorage(for: handle) else { return false }
        guard let record = try? await SharedContentMigrationStore(storage: storage).load()
        else { return false }
        guard let cb = record.circuitBreaker, let _ = cb.parkedAt else { return false }
        return cb.parkedUnderMigrationVersion == sharedContentMigrationVersion
    }
}
#endif
