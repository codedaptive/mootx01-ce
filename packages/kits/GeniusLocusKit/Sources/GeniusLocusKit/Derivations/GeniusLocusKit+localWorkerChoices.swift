import Foundation
import FactExtractionKit
import LatticeLib
import QueueKit
import SubstrateTypes
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    /// Only an installed active provider matching the accepted catalog is a
    /// local preset. Remote advertisements cannot populate this list.
    func localWorkerChoices(for handle: EstateHandle, taskID: String) async throws -> [QualifiedWorkerProfile] {
        guard let config = preferredWorkerConfigurations[handle] else { return [] }
        let context = try await preferredWorkerContext(for: handle, taskID: taskID)
        guard config.resourceClass <= (context?.device.localBudget ?? config.resourceClass) else { return [] }
        let package: String, recipe: String, quality: String?
        let shapes: Set<String>
        if taskID == FactDerivationAdapter.taskID, let extractor = factExtractors[handle], let activeRecipe = factExtractorRecipeIDs[handle] {
            package = "\(extractor.spec.modelID)@\(extractor.spec.modelVersion)"; recipe = activeRecipe; quality = nil
            shapes = extractor is any ShapedFactExtractor ? Set(FactShapeCatalog.shapes.map(\.id)) : [FactDerivationAdapter.shapeID]
        } else if taskID == LatticeSuggestionAdapter.taskID, let active = latticeScorers[handle],
                  active.scorer.supportedLanguages.contains(config.language) {
            package = active.scorer.packageID; recipe = active.scorer.providerRecipeID; quality = active.scorer.policyProfileID
            shapes = [LatticeSuggestionAdapter.shapeID]
        } else { return [] }
        return config.catalog.filter { $0.contractVersion > 0 && !$0.qualityProfileID.isEmpty && $0.taskID == taskID && $0.language == config.language
            && $0.packageID == package && $0.providerRecipeID == recipe && shapes.isSubset(of: $0.shapeIDs)
            && (quality == nil || quality == $0.qualityProfileID) }.sorted {
                $0.rank == $1.rank ? $0.qualityProfileID < $1.qualityProfileID : $0.rank > $1.rank
            }
    }
}
