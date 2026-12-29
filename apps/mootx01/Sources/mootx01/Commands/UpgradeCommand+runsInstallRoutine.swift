// UpgradeCommand+runsInstallRoutine.swift
//
// Whether an invocation converges the machine through the install routine.

import Foundation

extension UpgradeCommand {
    /// Whether this invocation converges the machine through the install
    /// routine. `--backfill-only` and a transient estate do not: they run the
    /// estate migration steps only (no required-model fetch, no plugin
    /// convergence, no restart).
    static func runsInstallRoutine(backfillOnly: Bool, transient: Bool) -> Bool {
        !(backfillOnly || transient)
    }
}
