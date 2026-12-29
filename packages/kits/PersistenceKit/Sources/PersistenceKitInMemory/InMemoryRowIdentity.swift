// InMemoryRowIdentity.swift

import Foundation
import PersistenceKit
import SubstrateTypes

/// The key a row is held under: its storage `RowKey` and, for a single-column
/// primary key, the primary-key text the SQLite backend stores for it (a
/// `.text` value as written, a `.uuid` value as its `uuidString`, which is
/// how both SQLite ports bind it). With no declared key, `rowKey` is a fresh
/// slot for each insert; notifications may share a decoded `row_id` instead.
///
/// The `RowKey` alone is not a row's identity. For a TEXT primary key it is
/// `RowKeyDerivation.deterministicRowKey(from:)`, which parses a UUID-shaped
/// id without regard to letter case, so `"2A69..."` and `"2a69..."` share one.
/// SQLite keeps those two ids as two rows (TEXT primary key, BINARY
/// collation), and so do shipped estates, where Swift wrote uppercase ids and
/// Rust lowercase ones. Keying by the text as well keeps them two rows here
/// too; keyed by `RowKey` alone, a write under the other spelling would
/// replace the row (upsert) or refuse as a duplicate (insert).
struct InMemoryRowIdentity: Hashable, Sendable {
    let rowKey: RowKey
    let primaryText: String?
}
