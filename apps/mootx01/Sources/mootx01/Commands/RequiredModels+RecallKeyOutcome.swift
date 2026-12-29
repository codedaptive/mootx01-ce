import Foundation
import MootProductIdentity

extension RequiredModels {
    enum RecallKeyOutcome: Equatable, Sendable {
        case written(key: String, value: MootProductIdentity.Settings.SettingValue)
        case kept(key: String)

        var line: String {
            switch self {
            case .written(let key, .string(let text)): "recall_compression.\(key) set to \(text)"
            case .written(let key, .bool(let flag)): "recall_compression.\(key) set to \(flag ? "true" : "false")"
            case .kept(let key): "recall_compression.\(key) already set; left as is"
            }
        }
    }
}
