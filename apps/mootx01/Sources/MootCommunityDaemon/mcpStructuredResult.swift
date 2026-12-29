// mcpStructuredResult.swift
// The capture family's MCP structured-result shape: a text frame and structuredContent carrying the same data.

import Foundation
import AriaMCP
import ServingLib

/// Wrap a typed result dictionary in the MCP tools/call structured-result shape.
///
/// The MCP result shape is:
///   { "content": [{"type": "text", "text": "<json>"}], "structuredContent": {...} }
///
/// Both the text frame and structuredContent carry the same data so clients
/// that parse either surface receive identical values.
func mcpStructuredResult(_ dict: [String: JSONValue]) -> JSONValue {
    // Serialise to the text frame using JSONSerialization for a stable wire format.
    // sortedKeys ensures deterministic ordering for downstream diffing.
    let anyDict = jsonAnyFromValue(.object(dict))
    guard let data = try? JSONSerialization.data(
        withJSONObject: anyDict as Any,
        options: [.sortedKeys]
    ) else {
        // Unreachable: the value tree only contains strings, booleans, arrays, and
        // objects — no types that JSONSerialization cannot handle.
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

/// Recursively convert a `JSONValue` tree to `Any` for JSONSerialization.
private func jsonAnyFromValue(_ value: JSONValue) -> Any {
    switch value {
    case .null:              return NSNull()
    case .bool(let b):       return b
    case .integer(let i):    return i
    case .double(let d):     return d
    case .string(let s):     return s
    case .array(let a):      return a.map { jsonAnyFromValue($0) }
    case .object(let o):
        var dict: [String: Any] = [:]
        for (k, v) in o { dict[k] = jsonAnyFromValue(v) }
        return dict
    }
}
