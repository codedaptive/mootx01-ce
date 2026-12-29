import Foundation
import IntellectusLib

extension GeniusLocusKit {
    func reportVerbError(verb: String, estateID: String) {
        guard !estateID.isEmpty else { return }
        Intellectus.report(.metric(
            name: GLKMetricName.verbError,
            value: 1.0,
            tags: ["estate_id": estateID, "verb": verb],
            ts: Date().timeIntervalSince1970
        ))
    }
}
