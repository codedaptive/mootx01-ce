import PersistenceKit

extension PersistenceKitBackend {
    func listJobs(statuses: [String], streamID: StreamID?) async throws -> [Job] {
        var predicates: [StoragePredicate] = [
            .in(Self.col("status"), statuses.map { .text($0) })]
        if let streamID {
            predicates.append(.eq(Self.col("stream_id"), .text(streamID.rawValue)))
        }
        let selection = StoragePredicate.all(predicates)
        let rows = try await StorageFailure.asBackendUnavailable {
            try await storage.rowStore.query(
                table: queueKitTableName,
                where: selection,
                orderBy: [OrderClause(column: Self.col("status"), direction: .descending)]
                    + Self.claimKeyOrder,
                limit: nil, offset: nil)
        }
        return rows.compactMap { try? Self.decodeRow($0) }
    }
}
