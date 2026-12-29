// JobStatus.swift


/// The lifecycle state of a vault job.
enum JobStatus: Sendable {
    case running
    case complete
    case failed
}
