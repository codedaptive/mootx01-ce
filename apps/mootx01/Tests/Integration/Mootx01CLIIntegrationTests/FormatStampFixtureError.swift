// FormatStampFixtureError.swift
//
// The error a format-stamp or mount fixture throws when it is not in the state a test needs.

#if os(macOS)
import Foundation
import SQLite3
import Testing
@_spi(Testing) import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import MootEstateOpen
@testable import MootInstallerCore
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

/// Raised when a fixture is not in the state a test needs. The test fails with this
/// text, so the failure names the fixture step and not the code under test.
struct FormatStampFixtureError: Error, CustomStringConvertible {
    let description: String

    init(_ description: String) {
        self.description = description
    }
}

#endif
