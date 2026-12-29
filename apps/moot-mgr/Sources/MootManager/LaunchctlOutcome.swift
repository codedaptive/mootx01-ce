// LaunchctlOutcome.swift
//
// How one launchctl run ended (MOOT_MGR_SPEC §17.4). Only the exit status and
// stdout are kept; stderr is never read. `DaemonServiceManager` maps each case
// to one of moot-mgr's own codes, so none of this reaches a response or a log.

/// The end of one launchctl run.
enum LaunchctlOutcome: Equatable, Sendable {
    /// The process exited with `status`; `output` is its whole stdout.
    case exited(status: Int32, output: String)
    /// The process ran past the time bound and was terminated.
    case timedOut
    /// stdout passed the size cap and the process was terminated.
    case outputTooLarge
    /// The process could not be started.
    case launchFailed
}
