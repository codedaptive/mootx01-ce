// SecurityHardeningSymlinkFixtures.swift
// SymlinkRefusalTests setup: a scratch directory and a unique estate URL inside it.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

extension SymlinkRefusalTests {

    /// Build a temp directory and return a unique DB URL within it.
    func tempDBURL(tag: String = UUID().uuidString) throws -> (URL, URL) {
        let dir = try PersistenceScratchDirectory.directory("symlink-refusal-\(tag)")
        let dbURL = dir.appendingPathComponent("estate.sqlite")
        return (dir, dbURL)
    }
}
