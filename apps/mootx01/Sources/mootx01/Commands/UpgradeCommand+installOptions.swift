// UpgradeCommand+installOptions.swift
//
// The install routine's options for an upgrade.

import Foundation

extension UpgradeCommand {
    /// The install routine's options for an upgrade: the agents restart unless
    /// `noRestart` (`--no-restart`, or the parent's agent hold restarts them
    /// instead), the permission tiers always (the step itself only touches
    /// existing entries), no host skipped.
    static func installOptions(noRestart: Bool) -> InstallConvergence.Options {
        InstallConvergence.Options(restartAgents: !noRestart, migratePermissions: true)
    }
}
