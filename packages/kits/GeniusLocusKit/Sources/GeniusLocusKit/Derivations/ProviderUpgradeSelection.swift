import Foundation

public enum ProviderUpgradeSelection {
    /// Both the accepted producer and replacement must have local qualification evidence.
    public static func target(accepted: DerivationResult, configuration: PreferredWorkerConfiguration,
                              feature: FeaturePreference) -> QualifiedWorkerProfile? {
        let shapes = Set(accepted.coverage.requestedShapeIDs)
        let matching = configuration.catalog.filter { $0.taskID == accepted.workKey.taskID
            && $0.language == configuration.language && $0.contractVersion > 0
            && !$0.qualityProfileID.isEmpty && shapes.isSubset(of: $0.shapeIDs) }
        guard let previousRank = matching.filter({ $0.packageID == accepted.packageID
            && $0.providerRecipeID == accepted.providerRecipeID && $0.qualityProfileID == accepted.qualityProfileID }).map(\.rank).max() else { return nil }
        return matching.filter { $0.rank > previousRank && (feature.desiredQualityProfile == nil
            || $0.qualityProfileID == feature.desiredQualityProfile) }.sorted {
                if $0.rank != $1.rank { return $0.rank > $1.rank }
                return [$0.qualityProfileID, $0.packageID, $0.providerRecipeID, String($0.contractVersion)].lexicographicallyPrecedes(
                    [$1.qualityProfileID, $1.packageID, $1.providerRecipeID, String($1.contractVersion)])
            }.first
    }
}
