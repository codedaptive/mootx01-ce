// PermissionsWriterTests+RetiredWorkPacket.swift
//
// Retired WorkPacket tools are never authorized on the mergeTiered install path.
// Part of the PermissionsWriter tests; the suite is declared in PermissionsWriterTests.swift.

import Testing
import Foundation
import AriaMCP
@testable import MootInstallerCore

extension PermissionsWriterTests {

    @Test("retired WorkPacket tools are omitted from the mergeTiered default install path")
    func retiredNameIsFilteredFromMergeTiered() throws {
        // mergeTiered is the default install path (InstallCommand calls it).
        // A retired name injected alongside a real name must not appear in
        // any tier under either namespace prefix, while the ordinary name
        // still lands in its classifier-assigned tier.
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        let settingsURL = dir.appendingPathComponent("settings.json")
        let retired = "moot_file_packet"  // retired
        let ordinary = "moot_memory_get"
        _ = try PermissionsWriter.mergeTiered(into: settingsURL, toolNames: [ordinary, retired])

        let perms = try readPermissions(settingsURL)
        let allEntries = Set(
            ((perms["allow"] as? [String]) ?? [])
            + ((perms["ask"] as? [String]) ?? [])
            + ((perms["deny"] as? [String]) ?? [])
        )

        // The ordinary name lands in its tier (allow for a read tool), under both prefixes.
        for prefix in PermissionsWriter.allPrefixes {
            #expect(allEntries.contains("\(prefix)\(ordinary)"),
                "ordinary tool \(ordinary) must appear in some tier under \(prefix)")
        }
        // The retired name must not appear under any prefix or in any tier.
        for prefix in PermissionsWriter.allPrefixes {
            #expect(!allEntries.contains("\(prefix)\(retired)"),
                "retired tool \(retired) must not appear in any tier under \(prefix)")
        }
    }
}
