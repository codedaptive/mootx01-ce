import Foundation
import ConvergenceKitFederation

/// Returns the first nonzero push count, or the last zero count on timeout.
func pushUntilNonzero(_ engine: FederationSyncEngine) async throws -> Int {
    // The deadline only bounds failure; a successful push returns immediately.
    let deadline = ContinuousClock.now.advanced(by: .seconds(30))
    while true {
        let pushed = try await engine.push().pushed
        if pushed > 0 || ContinuousClock.now >= deadline { return pushed }
        try await Task.sleep(for: .milliseconds(10))
    }
}

/// Returns once every opened stream terminates, or the failure deadline passes.
func waitForTermination(_ tally: StreamTally) async throws {
    // The deadline only bounds failure, not a settling interval.
    let deadline = ContinuousClock.now.advanced(by: .seconds(30))
    while tally.terminated < tally.observed && ContinuousClock.now < deadline {
        try await Task.sleep(for: .milliseconds(10))
    }
}
