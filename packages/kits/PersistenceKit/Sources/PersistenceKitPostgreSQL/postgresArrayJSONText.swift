// postgresArrayJSONText.swift
//
// The JSON text form a TypedValue array binds as.

import Foundation
import PersistenceKit

/// The text an array binds as (PERSISTENCEKIT_SPEC B-21): a JSON array written
/// by `JSONSerialization`, one element per value through `encodeForJSON`.
/// Pinned by Tests/Conformance/postgres_bind_values.tsv. A value JSONSerialization
/// refuses would raise an Objective-C exception that `try?` cannot catch, so
/// `encodeForJSON` hands it only JSON-representable values; the `[]` fallback
/// is unreachable and only keeps the function total.
func postgresArrayJSONText(_ values: [TypedValue]) -> String {
    let encoded = (try? JSONSerialization.data(withJSONObject: values.map(encodeForJSON))) ?? Data("[]".utf8)
    return String(decoding: encoded, as: UTF8.self)
}

private func encodeForJSON(_ v: TypedValue) -> Any {
    switch v {
    case .null: return NSNull()
    case .bool(let b): return b
    case .int(let i), .bitmap(let i): return i
    // JSON has no NaN or infinity, and JSONSerialization raises an uncatchable
    // exception on them; a non-finite float is null.
    case .float(let f): return f.isFinite ? f : NSNull()
    case .text(let s): return s
    case .uuid(let u): return u.uuidString
    // The shared text writer (PERSISTENCEKIT_SPEC I-3), as SQLite writes it.
    case .timestamp(let d): return ISO8601.string(from: d)
    // Blob, json, hlc, fingerprint and nested array elements are null.
    default: return NSNull()
    }
}
