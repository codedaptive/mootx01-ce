// LaneSingleFieldBody.swift
//
// The strict body of the lane POST routes that carry one id (the estate setup
// routes under `/api/lane/estate/` and `POST /api/lane/review/complete`): one
// JSON object with one string field, checked before any lane call.

import Foundation

/// Reads a `{"<key>": "<value>"}` request body.
enum LaneSingleFieldBody {
    /// `body`'s value at `key`. Nil unless `body` is a JSON object whose only key
    /// is `key` and whose value there is a non-empty string.
    static func string(_ body: Data, key: String) -> String? {
        guard let object = try? JSONSerialization.jsonObject(with: body) as? [String: Any], object.count == 1,
              let value = object[key] as? String, !value.isEmpty
        else { return nil }
        return value
    }
}
