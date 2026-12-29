// The one writer of fact extraction's `enabled`.

import Foundation

public extension GeniusLocusKit {

    /// Turn fact extraction on or off for the estate `handle` names: the only
    /// writer that changes `enabled` in its `feature_preference.fact-extraction`
    /// row (`setFeaturePreference` and `setWorkerPreferenceJSON` refuse that
    /// change; the table's `setSetting` refuses the key outright). It reads the stored row (an absent row
    /// reads as `FeaturePreference.absent(taskID:)`), sets `enabled`, keeps
    /// `desiredQualityProfile` and `upgradePolicy`, and writes it in the same
    /// transaction; `now` stamps the row. The fact-extraction gate
    /// (`factExtractionPermitted(for:)`) reads `enabled`.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` for a closed estate, and
    ///   for a close, or a close and reopen, during the write (the row stays
    ///   written); `DerivationStoreError.invalid` when the stored upgrade
    ///   policy does not validate (nothing written); a decode error for a
    ///   stored row that is not a feature preference.
    func setFactExtractionEnabled(_ enabled: Bool, for handle: EstateHandle, now: Date) async throws {
        let taskID = FactDerivationAdapter.taskID
        try await storeFeaturePreference(taskID: taskID, for: handle, now: now) { raw in
            let stored = try FeaturePreference.decoded(from: raw, taskID: taskID)
            return FeaturePreference(taskID: taskID, enabled: enabled,
                desiredQualityProfile: stored.desiredQualityProfile, upgradePolicy: stored.upgradePolicy)
        }
    }
}
