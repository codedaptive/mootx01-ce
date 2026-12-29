extension QueueKit {
    public func release(_ jobID: JobID, session: SessionID) async throws {
        try await backend.release(jobID, session: session)
    }
}
