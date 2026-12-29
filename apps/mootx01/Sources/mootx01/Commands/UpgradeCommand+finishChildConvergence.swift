// UpgradeCommand+finishChildConvergence.swift
//
// The parent's handling of the convergence child's outcome (macOS only).

import Foundation

#if os(macOS)
extension UpgradeCommand {
    /// Only a launch failure runs `fallback`, after the Rust port's one note (`after_reexec`);
    /// a launched child's failure is the child-convergence step's typed failure. Inside the
    /// upgrade's agent hold, the hold restarts the agents after either outcome.
    static func finishChildConvergence(_ outcome: ChildConvergenceOutcome,
                                       fallback: () async throws -> Void) async throws {
        switch outcome {
        case .converged: return
        case .unlaunchable(let cause):
            print("Note: converging with the previous binary — the installed one could not run (\(cause)).")
            try await fallback()
        case .childFailed(let status):
            throw UpgradeFailure.estateStep(.childConvergence, cause: .refused(.childFailed(status)))
        }
    }
}
#endif
