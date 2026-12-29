// preferenceTableRowOutput.swift
//
// What `preference get`/`set` prints for a preferences-table row.

import ArgumentParser
import Foundation
import ModelRuntimeKit
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import MootInstallerCore
import MootEstateOpen
import PersistenceKit
import PersistenceKitSQLite

/// What `preference get <key>` (`value` nil) or `preference set <key> <value>`
/// prints for a preferences-table row, or nil when `key` names no table row.
/// A set checks the value, writes the row stamped `now`, and prints the row
/// read back. Shared with the tests.
///
/// - Throws: `ValidationError` for a value the row does not take, or the
///   table's storage error.
func preferenceTableRowOutput(_ key: String, value: String?, table: EstatePreferenceTable, now: Date) async throws -> String? {
    guard let entry = preferenceTableKeys.first(where: { $0.row.rawValue == key }) else { return nil }
    guard let value else { return try await table.value(entry.row) ?? "default" }
    guard entry.values.contains(value) else {
        throw ValidationError("invalid value '\(value)' for '\(key)'; allowed: \(entry.values.joined(separator: ", "))")
    }
    try await table.set(entry.row, to: value, now: now)
    return "\(key) \(try await table.value(entry.row) ?? "default")"
}
