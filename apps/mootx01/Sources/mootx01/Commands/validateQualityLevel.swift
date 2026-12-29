// validateQualityLevel.swift
//
// The pre-open check of a quality level key and value.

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

/// Checks a quality level key and, for a set, its value, before any estate is
/// opened, so a refusal creates nothing.
///
/// - Throws: `ValidationError` with `FactQualityLevelError`'s text.
func validateQualityLevel(kind: String, value: String?) throws {
    guard FactQualityLevelSetting.kinds.contains(kind) else {
        throw ValidationError(FactQualityLevelError.unknownKind(kind).description)
    }
    if let value, FactQualityLevelSetting.level(named: value) == nil {
        throw ValidationError(FactQualityLevelError.invalidLevel(kind: kind, value: value).description)
    }
}
