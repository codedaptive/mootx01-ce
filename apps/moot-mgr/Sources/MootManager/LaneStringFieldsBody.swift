// LaneStringFieldsBody.swift
//
// The strict body of the review POST routes that carry more than one id, and of every LAN,
// Obsidian and transfer POST route (none to three fields): one JSON object with exactly the named string fields,
// checked before any lane call.

import Foundation

/// Reads a `{"<key>": "<value>", …}` request body with a fixed key set.
enum LaneStringFieldsBody {
    /// `body`'s values by key. Nil unless `body` is a JSON object whose key set
    /// is exactly `keys` and whose every value is a non-empty string.
    static func strings(_ body: Data, keys: Set<String>) -> [String: String]? {
        guard let object = try? JSONSerialization.jsonObject(with: body) as? [String: Any],
              Set(object.keys) == keys
        else { return nil }
        var strings: [String: String] = [:]
        for (key, value) in object {
            guard let string = value as? String, !string.isEmpty else { return nil }
            strings[key] = string
        }
        return strings
    }
}
