// obsidianMcpResult.swift
// The obsidian family's MCP structured-result shape, mirroring mcpStructuredResult (mcpStructuredResult.swift).

import Foundation
import AriaMCP
import ServingLib

/// Wrap a typed result dictionary in the MCP tools/call structured-result shape.
///
/// Both the text frame and structuredContent carry the same data — clients
/// that parse either surface receive identical values.
func obsidianMcpResult(_ dict: [String: JSONValue]) -> JSONValue {
    let anyDict = obsidianJsonAny(.object(dict))
    guard let data = try? JSONSerialization.data(
        withJSONObject: anyDict as Any,
        options: [.sortedKeys]
    ) else {
        // Unreachable: all values are strings, booleans, integers — no types
        // JSONSerialization cannot handle.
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
private func obsidianJsonAny(_ value: JSONValue) -> Any {
    switch value {
    case .null:             return NSNull()
    case .bool(let b):      return b
    case .integer(let i):   return i
    case .double(let d):    return d
    case .string(let s):    return s
    case .array(let a):     return a.map { obsidianJsonAny($0) }
    case .object(let o):
        var dict: [String: Any] = [:]
        for (k, v) in o { dict[k] = obsidianJsonAny(v) }
        return dict
    }
}
