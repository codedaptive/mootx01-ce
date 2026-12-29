// DoubleQuotedStringsOffTests+Paths.swift
// DoubleQuotedStringsOffTests setup: the Conformance folder and fixture copies. Not in Support/: #filePath resolves the folder by this file's depth.

import Testing
import Foundation
import CryptoKit
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteConfig
@testable import PersistenceKitSQLite
import SQLCipher

extension DoubleQuotedStringsOffTests {

    /// `Tests/Conformance`, found from this file's location in `Tests/PersistenceKitSQLiteTests`.
    static var conformanceDirectory: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Conformance", isDirectory: true)
    }

    /// Copies a checked-in fixture into the test's scratch directory. Consumers mutate only the copy, so the
    /// checked-in bytes both ports read stay as they were.
    static func copyFixture(_ variant: String) throws -> URL {
        let name = "historical_\(variant.lowercased()).flat.sqlite"
        let copy = PersistenceScratchDirectory.url(name)
        try FileManager.default.copyItem(at: conformanceDirectory.appendingPathComponent(name), to: copy)
        return copy
    }
}
