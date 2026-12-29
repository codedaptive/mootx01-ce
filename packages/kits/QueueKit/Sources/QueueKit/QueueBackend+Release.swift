public extension QueueBackend {
    func release(_ jobID: JobID, session: SessionID) async throws {
        throw QueueError.backendUnavailable(
            detail: "release unsupported by the mounted backend")
    }
}
