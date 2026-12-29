// SetupViewModel+ConvergenceOutcomeTests.swift
//
// ConvergenceDepthTests' tests of convergenceOutcome(from:) and of runConvergence
// with a recording fake install: outcomes, per-group mode, ids and names, vault
// posture, sequential completion and failure propagation.

import Foundation
import Testing
@testable import Mootx01Setup

extension ConvergenceDepthTests {

    // MARK: - Outcome

    @Test("every run ok: reinstalled, clients in group order, each carrying its group's depth")
    func everyRunOkIsReinstalledInGroupOrder() {
        let runs = [
            ConvergenceRun(
                group: ConvergenceGroup(depth: .plugin, clientIDs: ["claude-code"], displayNames: ["Claude Code"]),
                failed: []),
            ConvergenceRun(
                group: ConvergenceGroup(depth: .server,
                                        clientIDs: ["codex", "cursor"],
                                        displayNames: ["Codex (Desktop & CLI)", "Cursor"]),
                failed: []),
        ]
        #expect(SetupViewModel.convergenceOutcome(from: runs) == .reinstalled([
            ConvergedClient(displayName: "Claude Code", depth: .plugin),
            ConvergedClient(displayName: "Codex (Desktop & CLI)", depth: .server),
            ConvergedClient(displayName: "Cursor", depth: .server),
        ]))
    }

    @Test("one failed run: issue carries that run's failed lines")
    func oneFailedRunIsIssue() {
        // The only run failed, so every run failed and the outcome is .issue.
        // A failed run beside a successful one is .partial instead.
        let runs = [
            ConvergenceRun(
                group: ConvergenceGroup(depth: .server, clientIDs: ["cursor"], displayNames: ["Cursor"]),
                failed: ["mootx01 install exited 1", "boom"]),
        ]
        #expect(SetupViewModel.convergenceOutcome(from: runs) == .issue(["mootx01 install exited 1", "boom"]))
    }

    @Test("two failed runs: issue carries the failed lines of each failed run, in run order (extra case)")
    func twoFailedRunsConcatenateInRunOrder() {
        // Both runs failed, so the outcome is .issue with each run's lines in run order.
        let runs = [
            ConvergenceRun(
                group: ConvergenceGroup(depth: .plugin, clientIDs: ["claude-code"], displayNames: ["Claude Code"]),
                failed: ["first failure"]),
            ConvergenceRun(
                group: ConvergenceGroup(depth: .server, clientIDs: ["codex"], displayNames: ["Codex (Desktop & CLI)"]),
                failed: ["second failure", "tail"]),
        ]
        #expect(SetupViewModel.convergenceOutcome(from: runs) == .issue(["first failure", "second failure", "tail"]))
    }

    @Test("no runs at all: reinstalled with no clients, since no run failed")
    func noRunsIsReinstalledWithNoClients() {
        #expect(SetupViewModel.convergenceOutcome(from: []) == .reinstalled([]))
    }

    @Test("plugin group ok, server group failed: partial, with the plugin client reinstalled and the server lines as the issue")
    func pluginOkServerFailedIsPartial() {
        let runs = [
            ConvergenceRun(
                group: ConvergenceGroup(depth: .plugin, clientIDs: ["claude-code"], displayNames: ["Claude Code"]),
                failed: []),
            ConvergenceRun(
                group: ConvergenceGroup(depth: .server, clientIDs: ["cursor"], displayNames: ["Cursor"]),
                failed: ["mootx01 install exited 1", "boom"]),
        ]
        #expect(SetupViewModel.convergenceOutcome(from: runs) == .partial(
            reinstalled: [ConvergedClient(displayName: "Claude Code", depth: .plugin)],
            issue: ["mootx01 install exited 1", "boom"]))
    }

    @Test("plugin group failed, server group ok: partial, with the server clients reinstalled and the plugin lines as the issue")
    func pluginFailedServerOkIsPartial() {
        let runs = [
            ConvergenceRun(
                group: ConvergenceGroup(depth: .plugin, clientIDs: ["claude-code"], displayNames: ["Claude Code"]),
                failed: ["mootx01 install exited 1", "boom"]),
            ConvergenceRun(
                group: ConvergenceGroup(depth: .server, clientIDs: ["codex", "cursor"],
                                        displayNames: ["Codex (Desktop & CLI)", "Cursor"]),
                failed: []),
        ]
        #expect(SetupViewModel.convergenceOutcome(from: runs) == .partial(
            reinstalled: [
                ConvergedClient(displayName: "Codex (Desktop & CLI)", depth: .server),
                ConvergedClient(displayName: "Cursor", depth: .server),
            ],
            issue: ["mootx01 install exited 1", "boom"]))
    }

    @Test("partial over three runs: ok clients in group order, failed lines of every failed run in run order")
    func partialKeepsOkClientsInGroupOrderAndFailuresInRunOrder() {
        let runs = [
            ConvergenceRun(
                group: ConvergenceGroup(depth: .plugin, clientIDs: ["claude-code"], displayNames: ["Claude Code"]),
                failed: ["first failure"]),
            ConvergenceRun(
                group: ConvergenceGroup(depth: .server, clientIDs: ["codex", "cursor"],
                                        displayNames: ["Codex (Desktop & CLI)", "Cursor"]),
                failed: []),
            ConvergenceRun(
                group: ConvergenceGroup(depth: .server, clientIDs: ["continue"],
                                        displayNames: ["Continue (VS Code / JetBrains)"]),
                failed: ["second failure", "tail"]),
        ]
        #expect(SetupViewModel.convergenceOutcome(from: runs) == .partial(
            reinstalled: [
                ConvergedClient(displayName: "Codex (Desktop & CLI)", depth: .server),
                ConvergedClient(displayName: "Cursor", depth: .server),
            ],
            issue: ["first failure", "second failure", "tail"]))
    }

    // MARK: - Install execution

    private struct InstallCall: Equatable, Sendable {
        let launchPath: String
        let ids: String
        let mode: String
        let names: [String]
        let vaultOff: Bool
    }

    /// Records across suspension points without launching a process or using a real home.
    private actor RecordingInstall {
        private let failuresByMode: [String: [String]]
        private(set) var calls: [InstallCall] = []
        private(set) var events: [String] = []

        init(failuresByMode: [String: [String]] = [:]) {
            self.failuresByMode = failuresByMode
        }

        func install(
            launchPath: String, ids: String, mode: String, names: [String], vaultOff: Bool
        ) async -> ([String], [String]) {
            calls.append(InstallCall(
                launchPath: launchPath, ids: ids, mode: mode, names: names, vaultOff: vaultOff))
            events.append("start:\(mode)")
            // Let another task run between start and end so the event assertion
            // checks completion order, not just the order installs were started.
            await Task.yield()
            events.append("end:\(mode)")
            return (names, failuresByMode[mode] ?? [])
        }
    }

    private var installGroups: [ConvergenceGroup] {
        [
            ConvergenceGroup(depth: .plugin, clientIDs: ["claude-code"], displayNames: ["Claude Code"]),
            ConvergenceGroup(depth: .server, clientIDs: ["codex", "cursor"],
                             displayNames: ["Codex (Desktop & CLI)", "Cursor"]),
        ]
    }

    @Test("convergence installs plugin then server with each group's own mode, ids and names")
    func convergenceRunsEachGroupsOwnDepthInOrder() async {
        let recorder = RecordingInstall()
        let outcome = await SetupViewModel.runConvergence(
            groups: installGroups, launchPath: "/test/mootx01", vaultOff: false,
            install: recorder.install)
        let calls = await recorder.calls
        #expect(calls == [
            InstallCall(launchPath: "/test/mootx01", ids: "claude-code", mode: "plugin",
                        names: ["Claude Code"], vaultOff: false),
            InstallCall(launchPath: "/test/mootx01", ids: "codex,cursor", mode: "server",
                        names: ["Codex (Desktop & CLI)", "Cursor"], vaultOff: false),
        ])
        #expect(outcome == .reinstalled([
            ConvergedClient(displayName: "Claude Code", depth: .plugin),
            ConvergedClient(displayName: "Codex (Desktop & CLI)", depth: .server),
            ConvergedClient(displayName: "Cursor", depth: .server),
        ]))
    }

    @Test("convergence passes vault-off to every install group")
    func convergencePassesVaultOffToEveryRun() async {
        let recorder = RecordingInstall()
        _ = await SetupViewModel.runConvergence(
            groups: installGroups, launchPath: "/test/mootx01", vaultOff: true,
            install: recorder.install)
        let calls = await recorder.calls
        #expect(calls.count == 2)
        #expect(calls.map(\.vaultOff) == [true, true])
    }

    @Test("convergence awaits each install's end before starting the next group")
    func convergenceRunsGroupsSequentially() async {
        let recorder = RecordingInstall()
        _ = await SetupViewModel.runConvergence(
            groups: installGroups, launchPath: "/test/mootx01", vaultOff: false,
            install: recorder.install)
        let events = await recorder.events
        #expect(events == ["start:plugin", "end:plugin", "start:server", "end:server"])
    }

    @Test("a failing injected install yields an issue with its failure lines")
    func convergenceInstallFailureBecomesIssue() async {
        // Both groups fail, so the outcome is .issue. Both groups still run.
        let pluginLines = ["mootx01 install exited 1", "boom"]
        let serverLines = ["mootx01 install exited 2"]
        let recorder = RecordingInstall(failuresByMode: ["plugin": pluginLines, "server": serverLines])
        let outcome = await SetupViewModel.runConvergence(
            groups: installGroups, launchPath: "/test/mootx01", vaultOff: false,
            install: recorder.install)
        #expect(outcome == .issue(pluginLines + serverLines))
        let calls = await recorder.calls
        #expect(calls.count == 2)
    }

    @Test("plugin install ok, server install fails: partial, with the plugin client reinstalled and the server lines as the issue")
    func convergencePluginOkServerFailedIsPartial() async {
        let lines = ["mootx01 install exited 1", "boom"]
        let recorder = RecordingInstall(failuresByMode: ["server": lines])
        let outcome = await SetupViewModel.runConvergence(
            groups: installGroups, launchPath: "/test/mootx01", vaultOff: false,
            install: recorder.install)
        #expect(outcome == .partial(
            reinstalled: [ConvergedClient(displayName: "Claude Code", depth: .plugin)],
            issue: lines))
        let calls = await recorder.calls
        #expect(calls.count == 2)
    }

    @Test("plugin install fails, server install ok: partial, with the server clients reinstalled and the plugin lines as the issue")
    func convergencePluginFailedServerOkIsPartial() async {
        let lines = ["mootx01 install exited 1", "boom"]
        let recorder = RecordingInstall(failuresByMode: ["plugin": lines])
        let outcome = await SetupViewModel.runConvergence(
            groups: installGroups, launchPath: "/test/mootx01", vaultOff: false,
            install: recorder.install)
        #expect(outcome == .partial(
            reinstalled: [
                ConvergedClient(displayName: "Codex (Desktop & CLI)", depth: .server),
                ConvergedClient(displayName: "Cursor", depth: .server),
            ],
            issue: lines))
        let calls = await recorder.calls
        #expect(calls.count == 2)
    }
}
