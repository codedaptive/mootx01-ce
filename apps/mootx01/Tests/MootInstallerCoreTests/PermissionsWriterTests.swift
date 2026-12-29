// PermissionsWriterTests.swift
//
// Tests for permission classification, tiered and allow-all merges,
// tier inheritance, and prefix-based removal. The pinned inventory checks the
// classification table; a separate test checks the live tool projection.
// All I/O uses sandbox directories.
// This file holds the suite, its fixture and shared helpers; the tests live in
// PermissionsWriterTests+<behaviour>.swift beside this file.

import Testing
import Foundation
import AriaMCP
@testable import MootInstallerCore

@Suite("PermissionsWriter")
struct PermissionsWriterTests {

    /// Fixture surface exercising all three tiers under the current classification.
    let toolNames = [
        "moot_estate_ping",      // allow (read/diagnostic)
        "moot_estate_status",    // allow (read/diagnostic)
        "moot_list_lenses",      // allow (read/pure listing)
        "moot_memory_search",    // allow (read)
        "moot_file_memory",      // allow (additive-unconfirmed write)
        "moot_dream",            // ask (mutation of existing state)
        "moot_erase_memory",     // deny (destructive)
    ]

    // MARK: - Helpers

    func readPermissions(_ settingsURL: URL) throws -> [String: Any] {
        let data = try Data(contentsOf: settingsURL)
        let obj = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        return obj?["permissions"] as? [String: Any] ?? [:]
    }

    func makeSandboxDir() throws -> URL {
        let tmp = URL(fileURLWithPath: NSTemporaryDirectory())
            .appendingPathComponent("permwriter-test-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
        return tmp
    }
}
