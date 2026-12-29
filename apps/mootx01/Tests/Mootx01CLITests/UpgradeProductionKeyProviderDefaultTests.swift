// UpgradeProductionKeyProviderDefaultTests.swift
//
// The upgrade production key provider default suite (a sibling
// of UpgradeAbsentEstateTests.swift): outside any binding the macOS default is set.

#if os(macOS)
import ArgumentParser
import Foundation
@_spi(Testing) import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing
@testable import MootInstallerCore
@testable import mootx01

@Suite("upgrade production key provider default")
struct UpgradeProductionKeyProviderDefaultTests {
    /// Outside any binding the macOS default is the production provider, never nil. Only
    /// its presence is checked: calling it would open the real Keychain (S-161).
    @Test func macOSProductionKeyProviderDefaultIsNotNil() {
        #expect(UpgradeCommand.keyProvider != nil, "the macOS default must be Keychain custody, not nil")
    }
}
#endif
