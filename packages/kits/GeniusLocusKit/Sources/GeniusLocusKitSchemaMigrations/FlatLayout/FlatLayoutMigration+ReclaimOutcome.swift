#if GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG

import Foundation
import GeniusLocusKit

extension FlatLayoutMigration {

    public enum ReclaimOutcome: Sendable, Equatable {
        case moved(Outcome)
        case reclaimed(retired: [String], moved: [String])
        case refused(flat: URL, catalog: URL, reason: ReclaimRefusal)
    }
}

#endif
