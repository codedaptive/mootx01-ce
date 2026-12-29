// UpgradeCommand+executeConvergenceChild.swift
//
// Run the convergence child and classify how it ended (macOS only).

import Foundation

#if os(macOS)
extension UpgradeCommand {
    /// Run `process` and classify how it ended. `terminationStatus` holds the exit code for
    /// an exit and the signal number for an uncaught signal, so the reason decides which.
    static func executeConvergenceChild(_ process: Process) -> ChildConvergenceOutcome {
        do { try process.run() }
        catch { return .unlaunchable(error) }
        process.waitUntilExitByPolling()
        let status = process.terminationStatus
        if process.terminationReason == .uncaughtSignal { return .childFailed(status: .signal(status)) }
        return status == 0 ? .converged : .childFailed(status: .code(status))
    }
}
#endif
