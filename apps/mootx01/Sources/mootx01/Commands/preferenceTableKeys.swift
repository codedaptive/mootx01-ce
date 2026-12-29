// preferenceTableKeys.swift
//
// The estate preferences table rows `preference` reads and writes.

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

/// The estate preferences table rows `preference` reads and writes, each
/// with its values. Unset prints `default`.
let preferenceTableKeys: [(row: EstatePreferenceRow, values: [String])] = [
    (.factJudge, ["on", "off"]),
    (.factThresholdMode, ["bins", "curves"]),
    (.factReceiptBypass, ["on", "off"]),
    (.factExtractorUnit, ["gpu", "neural_engine"]),
]
