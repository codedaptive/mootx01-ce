// EventRow.swift
//
// EventRow: one decoded row of the event_samples table.

import Foundation
import PersistenceKit

/// A decoded event sample row from the `event_samples` table.
public struct EventRow: Sendable {
    /// Row's synthetic UUID.
    public let rowID: UUID
    /// EventKind raw string: "capture" or "think".
    public let kind: String
    /// NounType ordinal from SubstrateTypes.
    public let nounType: Int
    /// Row UUID string from the estate.
    public let rowIDStr: String
    /// Estate identifier string.
    public let estate: String
    /// Timestamp (converted back from ISO-8601 storage).
    public let ts: Date
    /// Consumer dropbox identifier.
    public let dropboxID: String

    /// Initialise from a `StorageRow`. Returns `nil` if required columns are absent or wrong type.
    init?(storageRow row: StorageRow) {
        guard
            let rowIDTyped = row["row_id"], case let .uuid(id) = rowIDTyped,
            let kindTyped = row[StatsStoreSchema.kindColumn], case let .text(k) = kindTyped,
            let nounTypeTyped = row[StatsStoreSchema.nounTypeColumn],
            case let .int(nt) = nounTypeTyped,
            let rowIDStrTyped = row[StatsStoreSchema.rowIDColumn],
            case let .text(rid) = rowIDStrTyped,
            let estateTyped = row[StatsStoreSchema.estateColumn],
            case let .text(est) = estateTyped,
            let tsTyped = row[StatsStoreSchema.tsColumn], case let .timestamp(t) = tsTyped,
            let dropboxTyped = row[StatsStoreSchema.dropboxIDColumn],
            case let .text(dbox) = dropboxTyped
        else { return nil }
        self.rowID = id
        self.kind = k
        self.nounType = Int(nt)
        self.rowIDStr = rid
        self.estate = est
        self.ts = t
        self.dropboxID = dbox
    }
}
