// transferMcpResult.swift
// Wraps a transfer-family result in the MCP tools/call structured-result shape.

import Foundation
import AriaMCP
import ServingLib

/// Wrap a typed result dictionary in the MCP tools/call structured-result shape.
///
/// Both the text frame and structuredContent carry identical data.
/// Mirrors the obsidianMcpResult helper pattern.
func transferMcpResult(_ dict: [String: JSONValue]) -> JSONValue {
    let anyDict = transferJsonAny(.object(dict))
    guard let data = try? JSONSerialization.data(
        withJSONObject: anyDict as Any,
        options: [.sortedKeys]
    ) else {
        // Unreachable: values are strings, booleans, integers, and nested
        // objects of those types — JSONSerialization cannot fail on these.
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
private func transferJsonAny(_ value: JSONValue) -> Any {
    switch value {
    case .null:            return NSNull()
    case .bool(let b):     return b
    case .integer(let i):  return Int(i)
    case .double(let d):   return d
    case .string(let s):   return s
    case .array(let a):    return a.map { transferJsonAny($0) }
    case .object(let o):
        var dict: [String: Any] = [:]
        for (k, v) in o { dict[k] = transferJsonAny(v) }
        return dict
    }
}
