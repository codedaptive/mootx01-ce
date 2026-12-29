// UpgradeReconciliationTests+RecordedDisable.swift
//
// MootInstallerCoreTests: UpgradeReconciliationTests' recorded plugin-disable tests
// and the settings fixtures and CLI-runner double only they use.

import Testing
import Foundation
@testable import MootInstallerCore

extension UpgradeReconciliationTests {

    // MARK: - Recorded plugin-disable survives upgrade

    @Test("an explicitly disabled plugin stays disabled across an upgrade-shaped apply")
    func recordedDisableSurvivesUpgrade() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try writeSettings(home: home, json: #"{"enabledPlugins":{"mootx01@mootx01":false}}"#)
        let fake = FakeClaudeCLIRunner()

        let outcome = try DepthInstaller.apply(
            clientID: "claude-code", depth: .plugin, homeDirectory: home,
            binaryPath: "/safe/bin/mootx01",
            preserveRecordedPluginDisable: true,
            claudeCLIRunner: fake)

        guard case .plugin = outcome else {
            Issue.record("expected .plugin outcome, got \(outcome)"); return
        }
        let settings = try readSettings(home: home)
        let enabled = settings["enabledPlugins"] as? [String: Any]
        #expect(enabled?[pluginID] as? Bool == false,
                "an upgrade must never override a recorded user disable")
        #expect(settings["extraKnownMarketplaces"] != nil,
                "the marketplace registration must still refresh so the package stays current")
    }

    @Test("control: with no recorded decision, upgrade-shaped apply still enables")
    func absentDecisionStillEnablesOnUpgrade() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try writeSettings(home: home, json: #"{"enabledPlugins":{}}"#)
        let fake = FakeClaudeCLIRunner()

        _ = try DepthInstaller.apply(
            clientID: "claude-code", depth: .plugin, homeDirectory: home,
            binaryPath: "/safe/bin/mootx01",
            preserveRecordedPluginDisable: true,
            claudeCLIRunner: fake)

        let enabled = try readSettings(home: home)["enabledPlugins"] as? [String: Any]
        #expect(enabled?[pluginID] as? Bool == true,
                "an absent entry is not a recorded decision; default enable applies")
    }

    @Test("control: install posture (default parameter) keeps enable-on-register")
    func installPostureStillEnables() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try writeSettings(home: home, json: #"{"enabledPlugins":{"mootx01@mootx01":false}}"#)
        let fake = FakeClaudeCLIRunner()

        // No preserveRecordedPluginDisable argument: mootx01 install's
        // posture — an explicit install run re-enables.
        _ = try DepthInstaller.apply(
            clientID: "claude-code", depth: .plugin, homeDirectory: home,
            binaryPath: "/safe/bin/mootx01",
            claudeCLIRunner: fake)

        let enabled = try readSettings(home: home)["enabledPlugins"] as? [String: Any]
        #expect(enabled?[pluginID] as? Bool == true,
                "explicit install is itself the user's decision to activate the plugin")
    }

    // MARK: - Fixtures

    private func writeSettings(home: URL, json: String) throws {
        let path = home.appendingPathComponent(".claude/settings.json")
        try FileManager.default.createDirectory(
            at: path.deletingLastPathComponent(), withIntermediateDirectories: true)
        try json.write(to: path, atomically: true, encoding: .utf8)
    }

    private func readSettings(home: URL) throws -> [String: Any] {
        let data = try Data(contentsOf: home.appendingPathComponent(".claude/settings.json"))
        return try #require(JSONSerialization.jsonObject(with: data) as? [String: Any])
    }

    private final class FakeClaudeCLIRunner: ClaudeCLIRunning, @unchecked Sendable {
        func run(arguments: [String]) -> Bool { true }
    }
}
