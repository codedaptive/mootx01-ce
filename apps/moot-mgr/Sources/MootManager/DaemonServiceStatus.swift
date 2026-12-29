// DaemonServiceStatus.swift
//
// The daemon job's state as launchctl reports it (MOOT_MGR_SPEC §17.4), served
// by `GET /api/lane/service`. Read from `print` output by
// DaemonServiceStatus+Print.swift.

/// Whether the job is loaded, whether it runs, and its pid when it has one.
struct DaemonServiceStatus: Equatable, Sendable {
    let loaded: Bool
    let running: Bool
    let pid: Int32?

    /// A job launchd does not know (`print` exit 113).
    static let notLoaded = DaemonServiceStatus(loaded: false, running: false, pid: nil)
}
