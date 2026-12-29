import QueueKit

actor RecordingQueueBackend: QueueBackend {
    private(set) var jobs: [Job] = []

    func write(_ job: Job) async throws { jobs.append(job) }

    func drainAvailable(limit: Int) async throws -> [(job: Job, sessionID: SessionID)] { [] }
    func drainAvailable(stream: StreamID, limit: Int) async throws -> [(job: Job, sessionID: SessionID)] { [] }
    func pendingCount() async throws -> Int { 0 }
    func watch(handler: @escaping @Sendable (Job, SessionID) async throws -> Void) async throws {}
    func complete(_ jobID: JobID, status: ObservationStatus, artifacts: [ArtifactRef]) async throws {}
    func inFlight() async throws -> [Job] { [] }
    func completed(streamID: StreamID?) async throws -> [Job] { [] }
}
