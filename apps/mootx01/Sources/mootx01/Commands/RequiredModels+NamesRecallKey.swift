import Foundation

extension RequiredModels {
    static func namesRecallKey(_ root: Any?, key: String) -> Bool {
        guard let section = (root as? [String: Any])?["recall_compression"] as? [String: Any] else { return false }
        if section[key] != nil { return true }
        guard let profiles = section["profiles"] as? [String: Any] else { return false }
        return profiles.values.contains { ($0 as? [String: Any])?[key] != nil }
    }
}
