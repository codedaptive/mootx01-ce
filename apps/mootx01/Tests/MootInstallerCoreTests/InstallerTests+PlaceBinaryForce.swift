// InstallerTests+PlaceBinaryForce.swift
//
// Installer tests: placeBinary force parameter and LaunchAgent.restart.

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallerTests {

    // MARK: - placeBinary force parameter

    // UpgradeCommand validation tests (--from path resolution, ValidationError paths)
    // require @testable import of the mootx01 executable target, which SPM does not
    // support. The underlying mechanisms are fully tested below via Installer and
    // LaunchAgent APIs. Integration-level UpgradeCommand behavior is verified by
    // the manual verification step.

    @Test("placeBinary force:false skips copy when source resolves to the installed path")
    func placeBinaryForceFalseSkipsWhenSourceEqualsInstalled() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let source = try makeFakeBinary(contents: "original")
        defer { try? FileManager.default.removeItem(at: source) }
        let placed = try Installer.placeBinary(sourcePath: source.path, homeDirectory: home)

        // Simulate running install from the already-placed binary (source IS dest).
        // force: false must skip the copy so the installed content is unchanged.
        _ = try Installer.placeBinary(sourcePath: placed, homeDirectory: home, force: false)

        let content = try String(contentsOfFile: placed, encoding: .utf8)
        #expect(content == "original",
                "force:false must not replace the installed binary when source resolves to dest")
    }

    @Test("placeBinary force:true copies a new binary over the installed one")
    func placeBinaryForceTrueCopiesNewSource() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let v1 = try makeFakeBinary(contents: "v1")
        defer { try? FileManager.default.removeItem(at: v1) }
        let placed = try Installer.placeBinary(sourcePath: v1.path, homeDirectory: home)

        // Upgrade from a different source binary with force: true.
        let v2 = try makeFakeBinary(contents: "v2")
        defer { try? FileManager.default.removeItem(at: v2) }
        _ = try Installer.placeBinary(sourcePath: v2.path, homeDirectory: home, force: true)

        let content = try String(contentsOfFile: placed, encoding: .utf8)
        #expect(content == "v2",
                "force:true must replace the installed binary with the new source")
    }

    #if os(macOS)
    @Test("LaunchAgent.restart returns .installed when no plists exist")
    func launchAgentRestartNoPlistsIsInstalled() {
        // When neither the daemon nor moot-mgr plist exists, restart skips both
        // bootstrap calls (nothing to restart) and returns .installed to signal
        // the post-upgrade state is ready.
        let home = URL(fileURLWithPath: NSTemporaryDirectory())
            .appendingPathComponent("la-restart-test-\(UUID().uuidString)", isDirectory: true)
        try? FileManager.default.createDirectory(at: home, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: home) }

        let status = LaunchAgent.restart(homeDirectory: home)
        if case .installed = status {
            // Expected: no plists → no launchctl calls → .installed return.
        } else {
            Issue.record("Expected .installed when no plists exist, got \(status)")
        }
    }
    #endif
}
