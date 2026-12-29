#if GLK_MIGRATION_V1_0_TO_V1_1
// GeniusLocusKit+sharedContentFault.swift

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
    /// Test seam: when non-nil, the migration throws `injectedFault` right
    /// AFTER persisting the named state — the resume-proof harness.
    package var _sharedContentFaultAfter: SharedContentMigrationState? {
        get { migrationFaultToken().flatMap(SharedContentMigrationState.init(rawValue:)) }
        set { setMigrationFaultToken(newValue?.rawValue) }
    }

    /// Install the fault-injection seam (test-only; single-use).
    package func _setSharedContentFault(_ state: SharedContentMigrationState?) {
        setMigrationFaultToken(state?.rawValue)
    }
}
#endif
