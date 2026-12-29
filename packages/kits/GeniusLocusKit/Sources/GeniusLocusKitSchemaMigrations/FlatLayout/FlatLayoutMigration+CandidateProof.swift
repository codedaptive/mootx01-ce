#if GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG

import Foundation
import GeniusLocusKit

extension FlatLayoutMigration {

    public enum CandidateProof: Sendable, Equatable {
        case seededOnly
        case refused(ReclaimRefusal)
    }
}

#endif
