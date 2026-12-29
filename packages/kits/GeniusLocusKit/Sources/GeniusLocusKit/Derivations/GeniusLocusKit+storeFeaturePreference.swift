// The one write path of a `feature_preference.<taskId>` row.

import Foundation
import SubstrateTypes

extension GeniusLocusKit {

    /// Store the `feature_preference.<taskId>` row: the one path
    /// `setFeaturePreference` and `setFactExtractionEnabled` share. In one
    /// table transaction it reads the stored value (nil when unset), lets
    /// `transform` make the new preference from it (a throw writes nothing),
    /// checks the result's upgrade policy and writes it; `now` stamps the row.
    /// Then it marks the fact-extraction and lattice-score census.
    ///
    /// - Throws: `DerivationStoreError.invalid` for an empty task or an
    ///   invalid upgrade policy (nothing written);
    ///   `GeniusLocusKitError.estateNotOpen` for a closed estate, and for a
    ///   close, or a close and reopen, during the row write (the row stays
    ///   written, no census is marked); what `transform` throws.
    func storeFeaturePreference(taskID: String, for handle: EstateHandle, now: Date,
                                _ transform: @escaping @Sendable (String?) throws -> FeaturePreference) async throws {
        guard !taskID.isEmpty else { throw DerivationStoreError.invalid("empty task") }
        let table = try preferenceTable(for: handle)
        let openGeneration = derivedRebuildGenerations[handle] // read before any await
        let estateID = handle.estateUUID.uuidString.lowercased()
        try await table.update(EstateSettingKeys.featurePreferencePrefix + taskID, now: now) { raw in
            let preference = try transform(raw)
            try preference.upgradePolicy.validate(taskID: taskID, estateID: estateID)
            return String(decoding: try JSONEncoder().encode(preference), as: UTF8.self)
        }
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        dutyBatchRan(.factExtraction, in: handle)
        dutyBatchRan(.latticeScore, in: handle)
    }
}
