import PersistenceKit

extension PersistenceKitBackend {
    func returnClaimedToNew(where selection: StoragePredicate) async throws -> Int {
        try await StorageFailure.asBackendUnavailable {
            try await storage.transaction(isolation: .serializable) { txn -> Int in
                try await txn.rowStore.update(
                    table: queueKitTableName,
                    values: [
                        "status": .text("new"),
                        "session_id": .null,
                    ],
                    where: .and([.eq(Self.col("status"), .text("cur")), selection]))
            }
        }
    }
}
