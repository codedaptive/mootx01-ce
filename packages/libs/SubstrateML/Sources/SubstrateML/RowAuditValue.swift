// RowAuditValue.swift
//
// Part of the row-replay attribute view; the overview is in RowAttributeView.swift.

import Foundation
import SubstrateTypes

// MARK: - Input types

/// A typed value payload for a single audit-log field write.
/// Mirrors the relevant cases of `GeniusLocusKit.UnifiedAuditValue`
/// but lives in SubstrateML to avoid a layering inversion.
public enum RowAuditValue: Sendable, Equatable {
    /// A 64-bit bitmap. Each set bit position becomes a separate
    /// attribute in `RowAttributeView`.
    case bitmap(UInt64)

    /// An integer value. Low byte is used as the attribute value.
    case integer(Int64)

    /// Absent / tombstone — produces no attribute.
    case null
}
