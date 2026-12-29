// LaunchctlRunning.swift
//
// The seam between the daemon service manager and launchctl (MOOT_MGR_SPEC
// §17.4): one call runs launchctl once with an argument array and answers how
// it ended. Production uses `SystemLaunchctl`; tests use a stub that records
// the arrays and never starts a process.

/// Runs launchctl once per call.
protocol LaunchctlRunning: Sendable {
    /// Run launchctl with exactly `arguments` and answer how it ended.
    func run(_ arguments: [String]) async -> LaunchctlOutcome
}
