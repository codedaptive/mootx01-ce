// UpgradeCommand+ChildConvergenceOutcome.swift
//
// How the re-executed convergence child ended (macOS only).

import Foundation

#if os(macOS)
extension UpgradeCommand {
    // Launch errors retain their actual Error. A launched child exposes only
    // its exit across the process boundary, not an owner's hidden typed error.
    // Not Equatable because the retained launch Error is an existential.
    enum ChildConvergenceOutcome {
        case converged
        case unlaunchable(any Error)
        case childFailed(status: ChildExit)
    }
}
#endif
