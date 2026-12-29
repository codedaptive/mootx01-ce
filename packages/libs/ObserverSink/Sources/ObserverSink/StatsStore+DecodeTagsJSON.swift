// StatsStore+DecodeTagsJSON.swift
//
// StatsStore.decodeTagsJSON(_:): decodes a stored tags TEXT into a tag map.

import Foundation

extension StatsStore {
    /// Decode a stored `tags` TEXT into a `[String: String]` map.
    ///
    /// Accepts any JSON object of string values, so the form this encoder writes
    /// and the `/`-escaped form both decode to the same map. A malformed `tags`
    /// TEXT, or one whose top-level value is not an object of string values,
    /// decodes to an empty map without error. This fallback is silent by design:
    /// one unreadable row must not fail the query that returned it, so the row
    /// loads with no tags and nothing is logged.
    static func decodeTagsJSON(_ json: String) -> [String: String] {
        guard let data = json.data(using: .utf8),
              let obj = try? JSONSerialization.jsonObject(with: data),
              let dict = obj as? [String: String]
        else { return [:] }
        return dict
    }
}
