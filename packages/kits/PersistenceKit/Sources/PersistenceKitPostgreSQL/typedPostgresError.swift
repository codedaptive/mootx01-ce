// typedPostgresError.swift
//
// Server SQLSTATE to typed StorageError, the pure half of the error table.

import Foundation
import PersistenceKit

// ─────────────────────────────────────────────────────────────────
// Driver error → StorageError (PERSISTENCEKIT_SPEC error table, B-2c).
//
// The rule is keyed on SQLSTATE, not on message text, so a server running
// with localised messages maps the same way:
//   23505 (unique_violation)              → duplicateKey
//   P0001 (raise_exception) whose message names "append-only"
//                                          → appendOnlyViolation
//   anything else                          → backendError (the driver text)
// The append-only message is our own trigger's text (PostgreSQLSchemaEmitter
// `appendOnlyFunctionSQL`: "table <name> is append-only"), never localised,
// so the message test there is exact rather than heuristic.
//
// The key string is "(unique constraint)" as SQLite and Rust write it. The
// server's DETAIL ("Key (id)=(...) already exists.") is NOT copied: it can
// carry the key value of an encrypted or private row into logs.
// ─────────────────────────────────────────────────────────────────

/// Map a server error's SQLSTATE, message and table name to the typed
/// `StorageError` the error table names, or `nil` when the error has no typed
/// variant (the caller then raises `backendError`). Pure, so it is tested
/// without a server.
func typedPostgresError(sqlState: String?, message: String?, tableName: String?) -> StorageError? {
    switch sqlState {
    case "23505":
        return .duplicateKey(table: tableName ?? "", key: "(unique constraint)")
    case "P0001":
        guard let message, message.hasSuffix(" is append-only") else { return nil }
        // "table <name> is append-only": the name sits between the fixed
        // prefix and suffix. Anything else leaves the table empty.
        var table = String(message.dropLast(" is append-only".count))
        if table.hasPrefix("table ") { table.removeFirst("table ".count) } else { table = "" }
        return .appendOnlyViolation(table: table)
    default:
        return nil
    }
}
