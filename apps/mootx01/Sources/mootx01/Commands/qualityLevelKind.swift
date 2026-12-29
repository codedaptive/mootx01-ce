// qualityLevelKind.swift
//
// The fact kind a quality level key names.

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

/// The fact kind a `fact_extraction.level.<kind>` key names, or nil when the
/// key is not a quality level key. The kind is not checked here.
func qualityLevelKind(_ key: String) -> String? {
    key.hasPrefix(FactQualityLevelSetting.keyPrefix) ? String(key.dropFirst(FactQualityLevelSetting.keyPrefix.count)) : nil
}
