// IndexCollation.swift
//
// The collations an index declaration may name.

import Foundation

/// A collation an index may declare for its text keys. Closed, so no free
/// text reaches index DDL.
public enum IndexCollation: String, Sendable, Equatable {
    /// Byte order: text keys compare by their UTF-8 bytes. PostgreSQL
    /// renders it `COLLATE "C"`.
    case byteOrder
}
