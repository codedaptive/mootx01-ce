// EnabledPlistContractTests.swift
//
// Tests for LAUNCHD + RESIDENT-SERVICE LIFECYCLE — installer side
// (the CORE-09 suites; their shared temp-home helper is in Core09InstallerTestsSupport.swift).
//
// Coverage:
//   • makeDaemonBundlePlistEnabled — enabled plist contract (RunAtLoad=true,
//     KeepAlive=true, same Arguments as the disabled variant)
//
// Pure plist generation (no filesystem, no launchctl).

import Foundation
import Testing
@testable import MootInstallerCore

// MARK: - Enabled plist contract

@Suite("CORE-09: enabled daemon-bundle plist (makeDaemonBundlePlistEnabled)")
struct EnabledPlistContractTests {

    private let testHome = URL(fileURLWithPath: "/Users/test", isDirectory: true)

    @Test("enabled plist has RunAtLoad=true and KeepAlive=true")
    func enabledFlags() throws {
        let plist = LaunchAgent.makeDaemonBundlePlistEnabled(homeDirectory: testHome)
        let data = Data(plist.utf8)
        let obj = try PropertyListSerialization.propertyList(from: data, format: nil)
        let dict = try #require(obj as? [String: Any])
        // Resident mode: the service registers ENABLED.
        #expect(dict["RunAtLoad"] as? Bool == true, "RunAtLoad must be true for an enabled install")
        #expect(dict["KeepAlive"] as? Bool == true, "KeepAlive must be true (documented restart policy)")
    }

    @Test("enabled plist carries the correct label")
    func correctLabel() throws {
        let plist = LaunchAgent.makeDaemonBundlePlistEnabled(homeDirectory: testHome)
        let data = Data(plist.utf8)
        let obj = try PropertyListSerialization.propertyList(from: data, format: nil)
        let dict = try #require(obj as? [String: Any])
        #expect(dict["Label"] as? String == DaemonBundle.launchAgentLabel)
    }

    @Test("enabled plist ProgramArguments point INSIDE the bundle (Contents/MacOS), never a raw binary")
    func programArgumentsInsideBundle() throws {
        let plist = LaunchAgent.makeDaemonBundlePlistEnabled(homeDirectory: testHome)
        let data = Data(plist.utf8)
        let obj = try PropertyListSerialization.propertyList(from: data, format: nil)
        let dict = try #require(obj as? [String: Any])
        let args = try #require(dict["ProgramArguments"] as? [String])
        #expect(args == DaemonBundle.programArguments(homeDirectory: testHome))
        #expect(args[0].contains("/Contents/MacOS/"))
        // The forbidden raw form: a bare CLI binary with "serve".
        #expect(!args.contains("serve"))
    }

    @Test("enabled and disabled plists are distinct (only the RunAtLoad/KeepAlive flags differ)")
    func enabledDistinctFromDisabled() throws {
        let enabled = LaunchAgent.makeDaemonBundlePlistEnabled(homeDirectory: testHome)
        let disabled = LaunchAgent.makeDaemonBundlePlist(homeDirectory: testHome)
        #expect(enabled != disabled, "enabled and disabled plists must differ")
        // Both parse as valid plists.
        _ = try PropertyListSerialization.propertyList(from: Data(enabled.utf8), format: nil)
        _ = try PropertyListSerialization.propertyList(from: Data(disabled.utf8), format: nil)
    }

}
