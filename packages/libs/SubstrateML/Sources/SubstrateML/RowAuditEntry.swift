// RowAuditEntry.swift
//
// Part of the row-replay attribute view; the overview is in RowAttributeView.swift.

import Foundation
import SubstrateTypes

/// One field write from an audit log. Used as the input to
/// `RowAttributeView.from(auditEntries:)`.
///
/// GeniusLocusKit's `EstateAssociationRuleMining` converts
/// `UnifiedAuditEntry` values to `RowAuditEntry` values before
/// calling the factory. This keeps the dependency graph clean:
/// SubstrateML never imports GeniusLocusKit types.
public struct RowAuditEntry: Sendable, Equatable {
    /// The row this write belongs to.
    public let rowID: UUID

    /// Storage tier, encoded as a raw string (e.g. "locus", "rag").
    /// Matches `AuditTier.rawValue` from GeniusLocusKit so grouping
    /// semantics are preserved through the conversion.
    public let tier: String

    /// Logical name of the field being written.
    public let fieldPath: String

    /// Hybrid logical clock at write time. Used for latest-wins
    /// deduplication within a row's field history.
    public let hlc: HLC

    /// The value written to this field.
    public let value: RowAuditValue

    public init(rowID: UUID, tier: String, fieldPath: String,
                hlc: HLC, value: RowAuditValue) {
        self.rowID = rowID
        self.tier = tier
        self.fieldPath = fieldPath
        self.hlc = hlc
        self.value = value
    }
}
