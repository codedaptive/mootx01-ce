// What a stored `feature_preference.<taskId>` row value reads as.

import Foundation

extension FeaturePreference {

    /// The preference the row value `raw` holds: its JSON decoded, or
    /// `absent(taskID:)` when `raw` is nil (the row is unset).
    static func decoded(from raw: String?, taskID: String) throws -> FeaturePreference {
        try raw.map { try JSONDecoder().decode(FeaturePreference.self, from: Data($0.utf8)) } ?? absent(taskID: taskID)
    }
}
