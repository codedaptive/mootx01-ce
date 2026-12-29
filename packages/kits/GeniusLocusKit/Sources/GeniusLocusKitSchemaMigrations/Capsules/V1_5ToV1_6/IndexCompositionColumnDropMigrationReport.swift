#if GLK_MIGRATION_V1_5_TO_V1_6
import CorpusKit
import Foundation
import MootProductIdentity
import GeniusLocusKit
import PersistenceKit
import os.log

/// What the capsule left behind.
public struct IndexCompositionColumnDropMigrationReport: Sendable, Equatable {
    /// The `CorpusKitIndexState` ledger version after the replay: the
    /// checkpoint schema version whose layout has no `composition_policy`.
    public let checkpointSchemaVersion: Int
    /// The estate format the capsule stamped.
    public let format: EstateFormatVersion

    public init(checkpointSchemaVersion: Int, format: EstateFormatVersion) {
        self.checkpointSchemaVersion = checkpointSchemaVersion
        self.format = format
    }
}
#endif
