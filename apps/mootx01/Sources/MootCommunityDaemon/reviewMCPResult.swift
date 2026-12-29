// reviewMCPResult.swift
// The review family's MCP structured-result envelope: a "content" text frame and a "structuredContent" object carrying identical data.

import Foundation
import AriaMCP
import ServingLib

/// Wrap a typed result dictionary in the MCP tools/call structured-result shape.
///
/// Mirrors the `mcpStructuredResult` helper (mcpStructuredResult.swift), scoped
/// to the review family so the two families keep separate helpers.
func reviewMCPResult(_ dict: [String: JSONValue]) -> JSONValue {
    let anyDict = reviewJSONAny(.object(dict))
    guard let data = try? JSONSerialization.data(
        withJSONObject: anyDict as Any,
        options: [.sortedKeys]
    ) else {
        // Unreachable: the value tree only contains strings, booleans, arrays, objects.
        return .object([:])
    }
    let text = String(decoding: data, as: UTF8.self)
    return .object([
        "content": .array([
            .object(["type": .string("text"), "text": .string(text)])
        ]),
        "structuredContent": .object(dict),
    ])
}

/// Recursively convert a JSONValue tree to Any for JSONSerialization.
private func reviewJSONAny(_ value: JSONValue) -> Any {
    switch value {
    case .null:             return NSNull()
    case .bool(let b):      return b
    case .integer(let i):   return i
    case .double(let d):    return d
    case .string(let s):    return s
    case .array(let a):     return a.map { reviewJSONAny($0) }
    case .object(let o):
        var dict: [String: Any] = [:]
        for (k, v) in o { dict[k] = reviewJSONAny(v) }
        return dict
    }
}
