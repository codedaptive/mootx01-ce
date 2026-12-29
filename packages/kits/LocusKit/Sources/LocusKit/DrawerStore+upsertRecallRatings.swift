import PersistenceKit

extension DrawerStore {
    public func upsertRecallRatings(_ ratings: [RecallRating]) async throws {
        if ratings.isEmpty { return }
        for rating in ratings {
            _ = try await storage.rowStore.upsert(
                table: "recall_ratings",
                values: [
                    "drawer_id": .text(rating.drawerID),
                    "rating": .float(rating.rating),
                    "contests": .int(Int64(rating.contests)),
                    "updated_at": .timestamp(rating.updatedAt),
                ],
                conflictColumns: ["drawer_id"]
            )
        }
    }
}
