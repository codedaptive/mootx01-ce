import Foundation
import FactExtractionKit
import LatticeLib
import QueueKit
import SubstrateTypes
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    /// Shared feature disable is meaningful even on a device with no catalog.
    /// Read from the preferences table's `feature_preference.<taskId>` row;
    /// an absent row reads as `FeaturePreference.absent(taskID:)`.
    func featurePreference(taskID: String, for handle: EstateHandle) async throws -> FeaturePreference {
        let raw = try await preferenceTable(for: handle).setting(EstateSettingKeys.featurePreferencePrefix + taskID)
        return try FeaturePreference.decoded(from: raw, taskID: taskID)
    }

    /// Store a feature preference in the preferences table's
    /// `feature_preference.<taskId>` row; `now` stamps it. A close, or a
    /// close and reopen, during the row write throws
    /// `GeniusLocusKitError.estateNotOpen` and marks no census: the row stays
    /// written.
    ///
    /// For fact extraction it refuses a change of `enabled`, with nothing
    /// written: `setFactExtractionEnabled` is that flag's one writer. The
    /// stored row is read in the write's transaction, and an absent row counts
    /// as disabled. A policy or profile edit that keeps `enabled` is stored.
    ///
    /// - Throws: `DerivationStoreError.invalid` for that refusal, an empty
    ///   task or an invalid upgrade policy; `GeniusLocusKitError.estateNotOpen`.
    func setFeaturePreference(_ preference: FeaturePreference, for handle: EstateHandle, now: Date) async throws {
        try await storeFeaturePreference(taskID: preference.taskID, for: handle, now: now) { raw in
            if preference.taskID == FactDerivationAdapter.taskID,
               try FeaturePreference.decoded(from: raw, taskID: preference.taskID).enabled != preference.enabled {
                throw DerivationStoreError.invalid(
                    "feature_preference.fact-extraction is set only through setFactExtractionEnabled")
            }
            return preference
        }
    }
}
