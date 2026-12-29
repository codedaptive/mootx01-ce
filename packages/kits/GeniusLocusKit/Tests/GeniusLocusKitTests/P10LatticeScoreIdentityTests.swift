import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import Testing

@Test func filingTaskHasIndependentWorkIdentityAndNegativeIsNotEmpty() throws {
    let revision = SourceRevision(estateID: UUID().uuidString.lowercased(),
        sourceID: UUID().uuidString.lowercased(), contentDigest: String(repeating: "a", count: 64),
        contextRevision: "fdc:500|kind:0|bitmap:0|parent:room")
    let policy = LatticeScorePolicy(catalogID: "fdc-catalog", policyRevision: "fdc-profile-v1",
        qualityRanks: ["qualified-fdc-en": 1], minimumScoreByProfile: ["qualified-fdc-en": 0.8])
    let work = LatticeSuggestionAdapter.workKey(sourceRevision: revision, policy: policy)
    #expect(work.taskID == "lattice-score")
    #expect(work.taskID != FactDerivationAdapter.taskID)
    #expect(work.catalogID == "fdc-catalog")
    #expect(LatticeSuggestionAdapter.outcome(disposition: .abstained, acceptedScore: false) == .filteredNegative)
    #expect(LatticeSuggestionAdapter.outcome(disposition: .scored, acceptedScore: false) == .filteredNegative)
    #expect(LatticeSuggestionAdapter.outcome(disposition: .partial, acceptedScore: false) == .partial)
}
