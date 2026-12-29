// UpgradeCommand+AgentsHold.swift
//
// How `mootx01 upgrade` holds the background agents across binary placement
// and tells the re-executed convergence child about it: the hold itself, the
// child's arguments and environment, and the child's reading of the hold
// marker. Also the estate's convergence debt record, which the held
// convergence resumes from.

import Foundation
import GeniusLocusKit
import MootInstallerCore

extension UpgradeCommand {
    /// The re-executed child's arguments. `--yes` because the convergence pass
    /// must never wait on a prompt; `--db` so it converges the estate this
    /// process resolved; `--no-restart` when the operator passed it or when
    /// this process holds the agents down (`UpgradeAgentsHold` restarts them
    /// after the child, so the child must not).
    static func convergenceChildArguments(db: String?, noRestart: Bool, agentsHeldByParent: Bool) -> [String] {
        ["upgrade", "--converge-only", "--yes"]
            + (db.map { ["--db", $0] } ?? [])
            + (noRestart || agentsHeldByParent ? ["--no-restart"] : [])
    }

    /// The re-executed child's environment: `base` (this process's, so the
    /// child converges under the same settings), the release payload
    /// directory, and the hold marker `UpgradeAgentsHold.childEnvironmentKey`
    /// set to "1" only when this process holds the agents; otherwise any
    /// inherited marker is removed, so a stale one cannot reach the child.
    static func convergenceChildEnvironment(
        base: [String: String], payloadDirectory: String, agentsHeldByParent: Bool
    ) -> [String: String] {
        var environment = base
        environment[RequiredModels.payloadDirectoryEnvironmentKey] = payloadDirectory
        environment[UpgradeAgentsHold.childEnvironmentKey] = agentsHeldByParent ? "1" : nil
        return environment
    }

    /// Whether the parent upgrade holds the agents: the marker is exactly "1".
    static func agentsHeldByParent(environment: [String: String]) -> Bool {
        environment[UpgradeAgentsHold.childEnvironmentKey] == "1"
    }

    /// The `ssc-facts-backfill` step's durable debt record, in the estate's
    /// own directory (beside `estate.pid`).
    static func sscDebtLedger(for estate: EstateRecord) -> ConvergeDebtLedger {
        ConvergeDebtLedger(estateDirectory: estate.directory)
    }

    #if os(macOS)
    /// The hold that stops the resident daemon, the management console and
    /// (when it covers it) the daemon provider bundle before the upgrade
    /// places binaries and restarts them after. Nil with
    /// `--no-restart` (the agents are left as they are) or when launchctl may
    /// not serve `home` (`UpgradeAgentsHold.launchd`).
    static func upgradeAgentsHold(noRestart: Bool, home: URL) -> UpgradeAgentsHold? {
        noRestart ? nil : UpgradeAgentsHold.launchd(homeDirectory: home, restart: {
            InstallConvergence.restartAgents(home: home)
        })
    }
    #endif
}
