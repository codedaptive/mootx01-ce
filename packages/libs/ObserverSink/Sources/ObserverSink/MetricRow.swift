// MetricRow.swift
//
// MetricRow: one decoded row of the metric_samples table.

import Foundation
import PersistenceKit

/// A decoded metric sample row from the `metric_samples` table.
public struct MetricRow: Sendable {
    /// Row's synthetic UUID (assigned by the store, not the emitter).
    public let rowID: UUID
    /// Dot-separated metric name.
    public let name: String
    /// Measured quantity.
    public let value: Double
    /// String key-value context.
    public let tags: [String: String]
    /// Timestamp (converted back from ISO-8601 storage).
    public let ts: Date
    /// Consumer dropbox identifier.
    public let dropboxID: String

    /// Initialise from a `StorageRow`. Returns `nil` if required columns are absent or wrong type.
    init?(storageRow row: StorageRow) {
        guard
            let rowIDTyped = row["row_id"], case let .uuid(id) = rowIDTyped,
            let nameTyped = row[StatsStoreSchema.nameColumn], case let .text(n) = nameTyped,
            let valueTyped = row[StatsStoreSchema.valueColumn], case let .float(v) = valueTyped,
            let tagsTyped = row[StatsStoreSchema.tagsColumn], case let .text(tagsStr) = tagsTyped,
            let tsTyped = row[StatsStoreSchema.tsColumn], case let .timestamp(t) = tsTyped,
            let dropboxTyped = row[StatsStoreSchema.dropboxIDColumn],
            case let .text(dbox) = dropboxTyped
        else { return nil }
        self.rowID = id
        self.name = n
        self.value = v
        self.tags = StatsStore.decodeTagsJSON(tagsStr)
        self.ts = t
        self.dropboxID = dbox
    }
}
