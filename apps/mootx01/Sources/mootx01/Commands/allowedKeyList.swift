// allowedKeyList.swift
//
// The allowed preference key list quoted by the preference commands and preferenceKey.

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

let allowedKeyList = FactExtractionSwitch.key + ", " + EstatePreferenceKey.allCases.map(\.rawValue).joined(separator: ", ")
    + ", " + preferenceTableKeys.map(\.row.rawValue).joined(separator: ", ")
    + ", \(FactQualityLevelSetting.keyPrefix)<kind>"
    + ", runtime_memory_budget_bytes, feature_preference.<taskId>, device_execution.<deviceId>.<taskId>"
