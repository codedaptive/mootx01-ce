import PersistenceKit

extension PersistenceKitBackend {
    public func release(_ jobID: JobID, session: SessionID) async throws {
        let moved = try await returnClaimedToNew(where: .and([
            .eq(Self.col("id"), .text(jobID.rawValue)),
            .eq(Self.col("session_id"), .text(session.rawValue)),
        ]))
        if moved == 0 {
            throw QueueError.jobNotFound(jobID)
        }
    }
}
