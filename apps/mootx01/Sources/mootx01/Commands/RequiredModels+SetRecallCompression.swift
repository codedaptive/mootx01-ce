import Foundation
import MootProductIdentity

extension RequiredModels {
    static func setRecallCompression(_ values: [(key: String, value: MootProductIdentity.Settings.SettingValue)],
                                     settingsDirectory: URL) throws -> [RecallKeyOutcome] {
        let root = (try? Data(contentsOf: settingsDirectory.appendingPathComponent("config.json")))
            .flatMap { try? JSONSerialization.jsonObject(with: $0) }
        let outcomes = recallKeyOutcomes(values, root: root)
        let written = outcomes.reduce(into: [String: MootProductIdentity.Settings.SettingValue]()) { result, outcome in
            if case .written(let key, let value) = outcome { result[key] = value }
        }
        if !written.isEmpty {
            try MootProductIdentity.Settings.writeValues(written, inSection: "recall_compression",
                                                         configurationDirectory: settingsDirectory)
        }
        return outcomes
    }
}
