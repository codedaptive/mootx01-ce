#if GLK_MIGRATION_V1_0_TO_V1_1
// GeniusLocusKit+sharedContentReclaimStatus.swift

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
    /// Migration/reclaim status for the estate status/admin surface: the
    /// persisted state and estimates plus the LIVE reclaimable-bytes figure
    /// from the storage maintenance surface. Read-only; safe to poll: it
    /// never declares the record table, so on an estate that never ran the
    /// migration (table absent) the persisted fields are nil.
    func sharedContentReclaimStatus(
        handle: EstateHandle
    ) async throws -> SharedContentReclaimStatus {
        guard let storage = try? migrationStorage(for: handle) else {
            return SharedContentReclaimStatus(
                state: nil, estimatedReclaimableBytes: nil,
                reclaimedBytes: nil, liveReclaimableBytes: nil)
        }
        let record = try? await SharedContentMigrationStore(storage: storage).load()
        let live: Int64?
        if let maintenance = storage as? any StorageMaintenance {
            live = try? await maintenance.estimatedReclaimableBytes()
        } else {
            live = nil
        }
        return SharedContentReclaimStatus(
            state: record?.state,
            estimatedReclaimableBytes: record?.estimatedReclaimableBytes,
            reclaimedBytes: record?.reclaimedBytes,
            liveReclaimableBytes: live)
    }
}
#endif
