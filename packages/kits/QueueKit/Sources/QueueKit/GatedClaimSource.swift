protocol GatedClaimSource {
    func claimIfOpen(stream: StreamID?, limit: Int) async throws -> [(job: Job, sessionID: SessionID)]?
}
