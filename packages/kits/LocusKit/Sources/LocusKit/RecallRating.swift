import Foundation
import PersistenceKit

/// One drawer's Bradley-Terry rating from the end-of-day tournament.
///
/// Persisted in the `recall_ratings` table (`drawer_id TEXT PRIMARY KEY,
/// rating REAL, contests INTEGER, updated_at TEXT`). `rating` is the
/// estimator's log-strength for the drawer; `contests` is the running count
/// of preference observations the drawer has taken part in across every
/// tournament pass; `updatedAt` is the tournament clock at the last write,
/// stored as ISO8601 TEXT per the fleet date-storage rule.
public struct RecallRating: Sendable, Equatable {
    /// The rated drawer's identifier (`recall_ratings.drawer_id`).
    public let drawerID: String

    /// Bradley-Terry log-strength for the drawer.
    public var rating: Double

    /// Number of preference observations the drawer has appeared in.
    public var contests: Int

    /// Clock of the tournament pass that last wrote this row.
    public var updatedAt: Date

    /// Designated initializer.
    public init(drawerID: String, rating: Double, contests: Int, updatedAt: Date) {
        self.drawerID = drawerID
        self.rating = rating
        self.contests = contests
        self.updatedAt = updatedAt
    }
}
