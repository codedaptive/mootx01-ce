// preferenceKey.swift
//
// The switch-key resolver; it quotes allowedKeyList (allowedKeyList.swift) when it refuses a key.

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

/// Resolves `<key>` to an `EstatePreferenceKey`, refusing anything outside
/// `allCases` with the allowed list in the message.
func preferenceKey(_ raw: String) throws -> EstatePreferenceKey {
    guard let key = EstatePreferenceKey(rawValue: raw) else {
        throw ValidationError("unknown preference '\(raw)'; allowed: \(allowedKeyList)")
    }
    return key
}
