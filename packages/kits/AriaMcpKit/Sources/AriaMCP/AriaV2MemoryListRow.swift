// One authorized memory-list row from a persistence snapshot.

import AriaMCPWire
import CryptoKit
import Foundation
import PersistenceKit
import ServingLib

/// A fully decoded, authorized row from one immutable persistence snapshot.
/// `projection` is the exact public row payload excluding `memory_id`; its
/// values participate in the revision identity so a projection change cannot
/// silently retain a continuation cursor.
public struct AriaV2MemoryListRow: Sendable, Equatable {
    public let memoryID: UUID
    /// The drawer's `eventTime`: when the remembered event happened, not when it
    /// was captured. `AriaV2MemoryListService.list(_:)` orders rows newest first by
    /// the millisecond the estate stores for this instant, and breaks ties by
    /// memory_id UUID bytes ascending. Two instants that store the same millisecond
    /// are a tie, not an ordering.
    public let eventTime: Date
    public let ancestryIDs: [UUID]
    public let ancestryNames: [String]
    public let eligibilityState: String
    public let visibilityState: String
    public let projection: [String: JSONValue]

    public init(
        memoryID: UUID,
        eventTime: Date,
        ancestryIDs: [UUID],
        ancestryNames: [String],
        eligibilityState: String,
        visibilityState: String,
        projection: [String: JSONValue]
    ) {
        self.memoryID = memoryID
        self.eventTime = eventTime
        self.ancestryIDs = ancestryIDs
        self.ancestryNames = ancestryNames
        self.eligibilityState = eligibilityState
        self.visibilityState = visibilityState
        self.projection = projection
    }
}
