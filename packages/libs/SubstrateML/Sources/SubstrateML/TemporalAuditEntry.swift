// TemporalAuditEntry.swift
//
// Part of the T-matrix temporal causality fold; the overview is in TemporalCausalityFold.swift.

import Foundation
import SubstrateTypes

/// One entry presented to TemporalCausalityFold.
///
/// Maps to `UnifiedAuditEntry` in GeniusLocusKit; only the fields the
/// fold needs are carried here. The caller extracts these fields at the
/// GeniusLocusKit boundary.
///
/// `fieldCoords` carries the (field, value) coordinate set for this
/// entry — one element per contributing field. For bitmap fields the
/// caller collapses the bitmap into one coordinate whose `valueRepr`
/// is "bitmap:\(v)". For other field types the caller maps one coord
/// per field. Only `capture` and `expunge` verbs contribute coordinates
/// (all other verbs are filtered out before constructing a
/// TemporalAuditEntry); the field is not verified here.
public struct TemporalAuditEntry: Sendable {
    /// HLC of the event — used for ordering and minute-delta math.
    public let hlc: HLC
    /// Field-value coordinate set for this entry.
    ///
    /// Non-empty for capture/expunge entries; empty entries do not
    /// contribute to T (they advance the watermark if HLC > startWatermark
    /// but emit no pairs).
    public let fieldCoords: [TemporalFieldCoord]

    public init(hlc: HLC, fieldCoords: [TemporalFieldCoord]) {
        self.hlc = hlc
        self.fieldCoords = fieldCoords
    }
}
