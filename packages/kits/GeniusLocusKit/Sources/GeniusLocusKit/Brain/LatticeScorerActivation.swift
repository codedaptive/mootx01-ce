import Foundation
import LatticeLib
import LocusKit
import PersistenceKit

public struct LatticeScorerActivation: Sendable {
    public let scorer: any LatticeScorer
    public let catalog: LatticeLabelCatalog
    public let policy: LatticeScorePolicy
    public init(scorer: any LatticeScorer, catalog: LatticeLabelCatalog,
                policy: LatticeScorePolicy) {
        self.scorer = scorer; self.catalog = catalog; self.policy = policy
    }
}
