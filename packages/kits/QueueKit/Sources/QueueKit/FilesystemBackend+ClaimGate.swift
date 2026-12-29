extension FilesystemBackend: GatedClaimSource {
    func claimIfOpen(stream: StreamID?, limit: Int) async throws -> [(job: Job, sessionID: SessionID)]? {
        if let claimGate, await !claimGate.mayClaim() { return nil }
        guard let stream else { return try claimFromNew(limit: limit) }
        return try claimFromNew(stream: stream, limit: limit)
    }

    public func drainAvailable(limit: Int) async throws -> [(job: Job, sessionID: SessionID)] {
        try await claimIfOpen(stream: nil, limit: limit) ?? []
    }

    public func drainAvailable(stream: StreamID, limit: Int) async throws -> [(job: Job, sessionID: SessionID)] {
        try await claimIfOpen(stream: stream, limit: limit) ?? []
    }
}
