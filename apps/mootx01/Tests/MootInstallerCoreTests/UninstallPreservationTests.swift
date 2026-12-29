// UninstallPreservationTests.swift
//
// Uninstall preservation contract for the daemon bundle (MACD-2c2): the owned
// artifacts are registrations and placed binaries, never estate data.

import Foundation
import Testing
@testable import MootInstallerCore

@Suite("Uninstall preservation contract (MACD-2c2)")
struct UninstallPreservationTests {

    @Test("owned artifacts are only registrations and placed binaries — never estate, receipts, or backups")
    func ownedArtifactsNeverTouchEstate() {
        let home = URL(fileURLWithPath: "/Users/test", isDirectory: true)
        let owned = DaemonBundle.ownedArtifactPaths(homeDirectory: home)
        #expect(!owned.isEmpty)
        for path in owned {
            #expect(
                path.hasPrefix("/Users/test/Library/LaunchAgents/")
                    || path.hasPrefix("/Users/test/.mootx01/")
                    || path.hasPrefix("/Users/test/.local/bin/"),
                "owned artifact escapes the owned roots: \(path)"
            )
            #expect(!path.contains("Application Support"))
            #expect(!path.contains("estate.sqlite"))
            #expect(!path.contains("mootx01.sqlite"))
            #expect(!path.contains("receipt"))
            #expect(!path.contains("backup"))
        }
        // The bundle and both plists are owned.
        #expect(owned.contains(DaemonBundle.installedBundleURL(homeDirectory: home).path))
        #expect(owned.contains(DaemonBundle.launchAgentPlistURL(homeDirectory: home).path))
    }
}
