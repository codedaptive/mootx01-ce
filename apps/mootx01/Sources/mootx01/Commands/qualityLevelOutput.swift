// qualityLevelOutput.swift
//
// What `preference get`/`set` prints for a quality level key.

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

/// What `preference get` (`value` nil) or `preference set` prints for a
/// quality level key, or nil when `key` is not one: the level read back (90
/// when unset), after a set as `<key> <level>`. Shared with the tests.
///
/// - Throws: `ValidationError` for an unknown kind or level (nothing
///   written), or the table's storage error.
func qualityLevelOutput(_ key: String, value: String?, table: EstatePreferenceTable, now: Date) async throws -> String? {
    guard let kind = qualityLevelKind(key) else { return nil }
    try validateQualityLevel(kind: kind, value: value)
    if let value { try await table.setQualityLevel(kind: kind, level: value, now: now) }
    let level = try await table.qualityLevelRows()[kind] ?? String(FactQualityLevelSetting.defaultLevel)
    return value == nil ? level : "\(key) \(level)"
}
