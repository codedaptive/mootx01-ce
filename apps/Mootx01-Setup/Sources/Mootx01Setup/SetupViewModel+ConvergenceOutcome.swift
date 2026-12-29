// SetupViewModel+ConvergenceOutcome.swift
//
// SetupViewModel's convergence runs: the sequential install loop and the fold
// of its runs into one ConvergenceOutcome.

import Foundation

extension SetupViewModel {
    /// Runs with nonempty failure lines fail; the others retain each client's
    /// name and depth in group order. All-success (including no runs) yields
    /// reinstalled, all-failure yields issue, and a mix yields partial. Failure
    /// lines retain run order.
    nonisolated static func convergenceOutcome(from runs: [ConvergenceRun]) -> ConvergenceOutcome {
        let failed = runs.flatMap(\.failed)
        let successfulRuns = runs.filter { $0.failed.isEmpty }
        let reinstalled = successfulRuns.flatMap { run in
            run.group.displayNames.map { ConvergedClient(displayName: $0, depth: run.group.depth) }
        }
        guard !failed.isEmpty else { return .reinstalled(reinstalled) }
        guard !successfulRuns.isEmpty else { return .issue(failed) }
        return .partial(reinstalled: reinstalled, issue: failed)
    }

    /// Awaits groups in their supplied order (plugin then server from
    /// `convergenceGroups`), using each group's depth and the same vault posture.
    /// Installs must not overlap: they share settings.json, the daemon plist and
    /// launchd. The injected installer has `runInstall`'s argument/result shape;
    /// failures are combined by `convergenceOutcome(from:)` without changing phase.
    nonisolated static func runConvergence(
        groups: [ConvergenceGroup], launchPath: String, vaultOff: Bool,
        install: @Sendable (String, String, String, [String], Bool) async -> ([String], [String])
    ) async -> ConvergenceOutcome {
        var runs: [ConvergenceRun] = []
        for group in groups {
            let (_, failed) = await install(
                launchPath, group.clientIDs.joined(separator: ","),
                group.depth.rawValue, group.displayNames, vaultOff)
            runs.append(ConvergenceRun(group: group, failed: failed))
        }
        return convergenceOutcome(from: runs)
    }
}
