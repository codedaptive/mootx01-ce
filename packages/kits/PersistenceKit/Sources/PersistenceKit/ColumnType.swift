// ColumnType.swift
//
// Logical column types of the PersistenceKit storage surface.

import Foundation

public enum ColumnType: String, Sendable, Hashable, Codable {
    case uuid
    case bitmap        // Int64 with bitwise semantics
    case text
    case timestamp
    case float         // Double precision
    case int           // Int64
    case bool
    case blob
    case json
    case hlc           // HLC stored as packed UInt64
    case fingerprint   // 32-byte blob
}
