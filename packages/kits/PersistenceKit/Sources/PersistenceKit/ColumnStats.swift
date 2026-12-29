// ColumnStats.swift
//
// Per-column aggregate statistics of a dataset table (`DatasetStore`).

import Foundation

/// Per-column aggregate statistics computed by the backend in SQL.
///
/// Floats for REAL columns use `TypedValue.float(Double)` (f64 only, never
/// f32) to guarantee identical JSON text on the tool surface across backends
/// (MX-TABULAR Parity law §Float discipline).
///
/// `min` and `max` are `.null` when the column contains no non-null values
/// (empty dataset or fully-null column).
public struct ColumnStats: Sendable, Equatable {
    /// Count of non-null values (`COUNT("col")` in SQL).
    public let count: Int64

    /// Count of distinct non-null values (`COUNT(DISTINCT "col")` in SQL).
    public let distinctCount: Int64

    /// Count of null values (`COUNT(*) - COUNT("col")` in SQL).
    public let nullCount: Int64

    /// Minimum non-null value, or `.null` when no non-null values exist.
    public let min: TypedValue

    /// Maximum non-null value, or `.null` when no non-null values exist.
    public let max: TypedValue

    public init(
        count: Int64,
        distinctCount: Int64,
        nullCount: Int64,
        min: TypedValue,
        max: TypedValue
    ) {
        self.count = count
        self.distinctCount = distinctCount
        self.nullCount = nullCount
        self.min = min
        self.max = max
    }
}
