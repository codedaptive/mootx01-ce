import PersistenceKit

extension PersistenceKitBackend {
    public func liveJobs(stream: StreamID) async throws -> [Job] {
        try await listJobs(statuses: ["new", "cur"], streamID: stream)
    }
}
