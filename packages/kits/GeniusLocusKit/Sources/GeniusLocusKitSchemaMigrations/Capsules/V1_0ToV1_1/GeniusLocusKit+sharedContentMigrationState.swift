#if GLK_MIGRATION_V1_0_TO_V1_1
// GeniusLocusKit+sharedContentMigrationState.swift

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
    /// The migration record's current state for the status surface (nil
    /// when no record exists — a fresh estate that never ran detection).
    ///
    /// Read-only: it never declares the record table. On an estate that
    /// never ran the migration the table is absent, the read fails, and the
    /// answer is nil. Creating the table here would write to a frozen estate
    /// on every status poll.
    func sharedContentMigrationState(
        handle: EstateHandle
    ) async throws -> SharedContentMigrationState? {
        guard let storage = try? migrationStorage(for: handle) else { return nil }
        return try? await SharedContentMigrationStore(storage: storage).load()?.state
    }
}
#endif
