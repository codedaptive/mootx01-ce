import Foundation

extension PalacePump {
    // MARK: - verify response readers (pure)

    /// True when any JSON object in a text block's first array-valued member
    /// (or a bare array block) carries `key == value`. Used for list-style
    /// verification (tunnels).
    static func anyArrayContains(textBlocks: [String], key: String, equals value: String) -> Bool {
        for block in textBlocks {
            guard let data = block.data(using: .utf8),
                  let parsed = try? JSONSerialization.jsonObject(with: data) else { continue }
            if let array = parsed as? [[String: Any]] {
                if array.contains(where: { ($0[key] as? String) == value }) { return true }
            } else if let object = parsed as? [String: Any] {
                for member in object.values {
                    if let array = member as? [[String: Any]],
                       array.contains(where: { ($0[key] as? String) == value }) {
                        return true
                    }
                }
            }
        }
        return false
    }

    /// True when the `facts` array in a kg_query response carries a fact with
    /// the given (normalized) predicate and clean object.
    static func factsContain(textBlocks: [String], predicate: String, object: String) -> Bool {
        for block in textBlocks {
            guard let data = block.data(using: .utf8),
                  let parsed = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
                  let facts = parsed["facts"] as? [[String: Any]] else { continue }
            if facts.contains(where: { ($0["predicate"] as? String) == predicate && ($0["object"] as? String) == object }) {
                return true
            }
        }
        return false
    }

    /// True when the `entries` array in a diary_read response carries an entry
    /// whose content (envelope stripped) equals `body`.
    static func diaryContains(textBlocks: [String], body: String) -> Bool {
        for block in textBlocks {
            guard let data = block.data(using: .utf8),
                  let parsed = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
                  let entries = parsed["entries"] as? [[String: Any]] else { continue }
            for entry in entries {
                guard let content = entry["content"] as? String else { continue }
                if (try? PalacePayloadEnvelope.decodeFields(content: content).body) == body { return true }
            }
        }
        return false
    }
}
