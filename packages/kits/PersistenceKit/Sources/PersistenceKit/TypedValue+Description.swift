// TypedValue+Description.swift
//
// Type name and null test for a TypedValue.

import Foundation

public extension TypedValue {
    var typeDescription: String {
        switch self {
        case .null: return "null"
        case .bool: return "bool"
        case .int: return "int"
        case .bitmap: return "bitmap"
        case .float: return "float"
        case .text: return "text"
        case .blob: return "blob"
        case .uuid: return "uuid"
        case .timestamp: return "timestamp"
        case .json: return "json"
        case .hlc: return "hlc"
        case .fingerprint: return "fingerprint"
        case .array: return "array"
        }
    }

    var isNull: Bool {
        if case .null = self { return true }
        return false
    }
}
