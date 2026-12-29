import Foundation
import FactExtractionKit
import LatticeLib
import QueueKit
import SubstrateTypes
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    func providerUpgradeSourceIsCurrent(_ work: WorkKey, for handle: EstateHandle) async throws -> Bool {
        guard work.sourceRevision.estateID == handle.estateUUID.uuidString.lowercased(),
              let source = try await estate(for: handle).getDrawers(ids: [work.sourceRevision.sourceID]).first,
              source.isFactExtractionSource else { return false }
        if work.taskID == LatticeSuggestionAdapter.taskID {
            return LatticeSuggestionAdapter.eligible(adjectiveBitmap: source.adjectiveBitmap, tombstoned: source.tombstonedAt != nil)
                && LatticeSuggestionAdapter.sourceRevision(estateID: handle.estateUUID.uuidString.lowercased(), source: source) == work.sourceRevision
        }
        let estateID = handle.estateUUID.uuidString.lowercased()
        // A fact-extraction selection is current only as one of the two keys
        // this build files for the source (the legacy or the typed key):
        // a key for edited content, or under a typed revision this build does not
        // file, names work no producer here can redo.
        if work.taskID == FactDerivationAdapter.taskID {
            return work == FactDerivationAdapter.workKey(estateID: estateID, source: source)
                || work == FactDerivationAdapter.typedWorkKey(estateID: estateID, source: source)
        }
        return FactDerivationAdapter.sourceRevision(estateID: estateID, source: source) == work.sourceRevision
    }
}
