// postgresServerTypes.swift
//
// The PostgreSQL server types each declared column type reads from.

import PersistenceKit
@preconcurrency import PostgresNIO

/// The PostgreSQL server types a declared column type reads from
/// (PERSISTENCEKIT_SPEC I-3a). The extension types citext, ltree, lquery and
/// ltxtquery are not listed: their OIDs are assigned per database, and no
/// PersistenceKit DDL emits them.
func postgresServerTypes(readAs type: ColumnType) -> [PostgresDataType] {
    switch type {
    case .uuid: return [.uuid]
    case .bitmap, .int, .hlc: return [.int8]
    case .text: return [.text, .varchar, .bpchar, .name, .unknown]
    case .timestamp: return [.timestamptz]
    case .float: return [.float8]
    case .bool: return [.bool]
    case .blob, .fingerprint: return [.bytea]
    case .json: return [.json, .jsonb, .text]
    }
}
