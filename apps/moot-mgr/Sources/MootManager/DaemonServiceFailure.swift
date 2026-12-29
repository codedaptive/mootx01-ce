// DaemonServiceFailure.swift
//
// Why a service route did not do what it was asked (MOOT_MGR_SPEC §17.4).
// These are moot-mgr's own codes, not the daemon's: the routes answer
// `{"error":"<code>"}` with the status here, and never pass on anything
// launchctl printed or its exit status.

/// A failed service read, start or stop.
enum DaemonServiceFailure: Error, Equatable, Sendable {
    /// A start or stop is already in flight.
    case busy
    /// The job is not loaded and its plist does not exist.
    case notInstalled
    /// launchctl could not start, or exited with a status the step does not accept.
    case launchctlFailed
    /// launchctl ran past its time bound.
    case launchctlTimeout
    /// launchctl's output passed the size cap or did not read as a job state.
    case launchctlUnreadable

    /// The `error` code the route answers.
    var code: String {
        switch self {
        case .busy: "service_busy"
        case .notInstalled: "service_not_installed"
        case .launchctlFailed: "launchctl_failed"
        case .launchctlTimeout: "launchctl_timeout"
        case .launchctlUnreadable: "launchctl_unreadable"
        }
    }

    /// The route's HTTP status: 409 for a state the caller can resolve, 502
    /// when launchctl itself failed.
    var httpStatus: Int {
        switch self {
        case .busy, .notInstalled: 409
        case .launchctlFailed, .launchctlTimeout, .launchctlUnreadable: 502
        }
    }
}
