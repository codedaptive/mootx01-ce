// TableChange.swift
//
// A row-change notification delivered by StorageObserver.observe.

import Foundation
import SubstrateTypes

public struct TableChange: Sendable {
    public let table: String
    public let event: StorageEvent
    public let rowKey: RowKey?
    public let values: [String: TypedValue]?
    public let hlc: HLC?
    /// The origin of the write that produced this change notification.
    /// Defaults to `.local`; set to `.syncApply` by the sync-tagged write
    /// paths (`insertSync`, `upsertSync`, `deleteSync`) used by `applyInbound`.
    public let origin: ChangeOrigin
    /// The set of column names that actually changed in this write.
    ///
    /// - `nil` (default): unknown — treat as "all columns potentially changed."
    ///   Backends that do not read the pre-write row stamp `nil` here. Consumers
    ///   must fall back to whole-row semantics.
    /// - Non-nil: the exact set of columns whose stored value differed between
    ///   the pre-write and post-write row. For inserts this is all columns in the
    ///   stored row. For deletes this is always `nil` (no column-level information
    ///   is meaningful on a tombstone).
    ///
    /// Stamped by both InMemory and SQLite backends (CVK-WB4). SQLite pre-reads
    /// the existing row to compute the diff for an upsert, and for an update
    /// only when a subscription receives the table's updates; the key-only
    /// change an unobserved SQLite update gives a later subscriber carries `nil` here and `nil` `values`.
    ///
    /// Consumed by ConvergenceKit:
    ///   - `recordOutbound` storm-kill: when present and every changed column is
    ///     excluded, the outbox entry is dropped even for mixed-column tables.
    ///   - `fieldLevelLWW` stamping: only changed columns receive a new HLC; when
    ///     nil, all present columns are stamped (original coarse behavior).
    public let changedColumns: Set<String>?

    public init(
        table: String,
        event: StorageEvent,
        rowKey: RowKey? = nil,
        values: [String: TypedValue]? = nil,
        hlc: HLC? = nil,
        origin: ChangeOrigin = .local,
        changedColumns: Set<String>? = nil
    ) {
        self.table = table
        self.event = event
        self.rowKey = rowKey
        self.values = values
        self.hlc = hlc
        self.origin = origin
        self.changedColumns = changedColumns
    }
}
