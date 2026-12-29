// TemporalFieldCoord.swift
//
// Part of the T-matrix temporal causality fold; the overview is in TemporalCausalityFold.swift.

import Foundation
import SubstrateTypes

// MARK: - Input types

/// A field-value coordinate as seen by TemporalCausalityFold.
///
/// Maps to `MatrixValueCoord` in GeniusLocusKit; the caller converts
/// at the kit boundary. A stable string representation is used for
/// the value so the fold can function without importing the
/// GeniusLocusKit-defined `UnifiedAuditValue` enum.
public struct TemporalFieldCoord: Hashable, Sendable, Codable {
    /// Field identifier — same string as `UnifiedAuditEntry.fieldPath`
    /// in GeniusLocusKit.
    public let fieldPath: String
    /// Stable string representation of the after-value.
    ///
    /// Callers encode values as:
    ///   - `.bitmap(v)`  → "bitmap:\(v)"
    ///   - `.string(s)`  → "string:\(s)"
    ///   - `.integer(v)` → "integer:\(v)"
    ///   - `.bytes(b)`   → "bytes:\(b.count):\(b.prefix(4)…)"
    ///   - `.null`       → "null"
    ///
    /// Consistent with how GeniusLocusKit builds MatrixValueCoord for
    /// the O-matrix, adjusted to a flat string to avoid referencing
    /// UnifiedAuditValue here.
    public let valueRepr: String

    public init(fieldPath: String, valueRepr: String) {
        self.fieldPath = fieldPath
        self.valueRepr = valueRepr
    }
}
