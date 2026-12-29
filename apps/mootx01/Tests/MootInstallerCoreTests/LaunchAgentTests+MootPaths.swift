// LaunchAgentTests+MootPaths.swift
//
// MootPaths helpers: moot-mgr and daemon path resolution.
// Part of the LaunchAgentTests suite (described in LaunchAgentTests.swift).

import Foundation
import Testing
@testable import MootInstallerCore

extension LaunchAgentTests {

    // MARK: - Paths

    @Test func mgrBinaryAndSymlinkPaths() {
        let home = URL(fileURLWithPath: "/Users/test", isDirectory: true)
        #expect(
            MootPaths.installedMgrBinaryURL(homeDirectory: home).path ==
            "/Users/test/.mootx01/bin/moot-mgr"
        )
        #expect(
            MootPaths.mgrSymlinkURL(homeDirectory: home).path ==
            "/Users/test/.local/bin/moot-mgr"
        )
        #expect(
            MootPaths.logsDirURL(homeDirectory: home).path ==
            "/Users/test/.mootx01/logs"
        )
        #expect(
            MootPaths.launchAgentPlistURL(homeDirectory: home).path ==
            "/Users/test/Library/LaunchAgents/com.mootx01.mgr.plist"
        )
        #expect(MootPaths.launchAgentLabel == "com.mootx01.mgr")
    }

    @Test func daemonPaths() {
        let home = URL(fileURLWithPath: "/Users/test")
        #expect(MootPaths.daemonLabel == "com.mootx01.daemon")
        #expect(
            MootPaths.daemonPlistURL(homeDirectory: home).path ==
            "/Users/test/Library/LaunchAgents/com.mootx01.daemon.plist"
        )
        let dataDir = URL(fileURLWithPath: "/Users/test/Library/Application Support/com.mootx01.ce")
        #expect(
            MootPaths.daemonStatsStorePath(dataDir: dataDir) ==
            "/Users/test/Library/Application Support/com.mootx01.ce/moot-mgr/stats.sqlite"
        )
    }
}
