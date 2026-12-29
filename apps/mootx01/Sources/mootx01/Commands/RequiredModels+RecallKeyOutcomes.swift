import Foundation
import MootProductIdentity

extension RequiredModels {
    static func recallKeyOutcomes(_ values: [(key: String, value: MootProductIdentity.Settings.SettingValue)],
                                  root: Any?) -> [RecallKeyOutcome] {
        let section = (root as? [String: Any])?["recall_compression"] as? [String: Any]
        return values.map { entry in
            let kept = entry.key == "enabled" ? section?["enabled"] != nil : namesRecallKey(root, key: entry.key)
            return kept ? .kept(key: entry.key) : .written(key: entry.key, value: entry.value)
        }
    }
}
