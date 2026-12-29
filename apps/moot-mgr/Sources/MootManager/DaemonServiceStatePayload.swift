// DaemonServiceStatePayload.swift
//
// The body of `GET /api/lane/service` (MOOT_MGR_SPEC §17.4):
// `{"loaded":bool,"running":bool,"pid":int}`, with no `pid` key when the job
// has none.

/// The job state the service read answers.
struct DaemonServiceStatePayload: Encodable, Equatable, Sendable {
    let loaded: Bool
    let running: Bool
    let pid: Int32?

    init(status: DaemonServiceStatus) {
        loaded = status.loaded
        running = status.running
        pid = status.pid
    }
}
