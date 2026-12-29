// ColumnRole.swift
//
// The temporal role a column may play in as-of filtering.

import Foundation

/// Semantic role of a column within the as-of temporal filter
///. Columns tagged with a role participate in the
/// temporal validity window: `created_hlc <= T AND
/// (tombstoned_hlc IS NULL OR tombstoned_hlc > T)`.
/// Kits declare roles at schema time; PersistenceKit uses them to
/// push the filter into the engine without knowing kit-specific
/// column names.
public enum ColumnRole: String, Sendable, Equatable {
    /// The HLC at which the row became valid.
    case createdHlc
    /// The HLC at which the row was superseded or deleted. Nullable
    /// by convention — a nil tombstone means "still live."
    case tombstonedHlc
}
