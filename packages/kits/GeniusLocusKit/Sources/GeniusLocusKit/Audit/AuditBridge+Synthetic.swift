// AuditBridge+Synthetic.swift
//
// Converts LocusKit `AuditEvent` snapshots into `UnifiedAuditEntry`
// values for the `.locus` tier. Each AuditEvent records one
// row-verb event (capture or per-column mutation); the bridge
// expands it into one UnifiedAuditEntry per column that changed,
// because the unified log's downstream consumers (MatrixTier,
// AuditProjection, EnrichmentPipeline) index by `fieldPath` per
// column.
//
// Identity, not migration: the unified id is a SHA-256 content
// address derived from the converted fields (UnifiedAuditEntry's
// computing initializer does this). Re-bridging the same event
// produces the same id and the G-Set deduplicates — `feedAuditLog`
// is idempotent.
//
// HLC: the event's own HLC is the unified entry's HLC and passes
// through verbatim.

import Foundation
import LocusKit
import SubstrateTypes

extension AuditBridge {
    // MARK: - Synthetic (non-drawer) entries

    /// The six verbs that describe a grant-lifecycle or sensitivity-unlock
    /// event rather than a drawer mutation. See `syntheticEntry(for:verb:)`.
    static let syntheticVerbs: Set<UnifiedAuditVerb> = [
        .grantIssued, .grantRevoked,
        .sensitivityGrantIssued, .sensitivityGrantDenied,
        .sensitivityGrantRevoked, .sensitivityReadUnderGrant,
    ]

    /// Build the single `UnifiedAuditEntry` a synthetic (grant/sensitivity)
    /// event represents.
    ///
    /// These events have no drawer row to diff three bitmap columns
    /// against, so `appendGrantAuditEntry` / `appendSensitivityAuditEntry`
    /// repurpose the event's bitmap slots as a `(kind, payload)` pair
    /// (see `SyntheticAuditValueCodec`) instead of real column state, and
    /// stamp the grant id / drawer id into `rowId` and the custody-mode or
    /// sensitivity-tier token into `reason`. This decodes that shape back
    /// into one `UnifiedAuditEntry`:
    ///   - fieldPath: `event.reason` (the custody-mode / tier token) — the
    ///     synthetic-write convention both call sites share.
    ///   - beforeValue: decoded from `event.beforeBitmaps`, or `.null` when
    ///     absent (the event's own capture — no synthetic write ever
    ///     passes a genuinely-nil beforeBitmaps; every call sets it, even
    ///     when the represented value is `.null`).
    ///   - afterValue: decoded from `event.afterBitmaps`.
    static func syntheticEntry(for event: AuditEvent, verb: UnifiedAuditVerb) -> UnifiedAuditEntry {
        let before: UnifiedAuditValue
        if let beforeBitmaps = event.beforeBitmaps {
            before = SyntheticAuditValueCodec.decode(
                kind: beforeBitmaps.provenance, payload: beforeBitmaps.adjective
            )
        } else {
            before = .null
        }
        let after = SyntheticAuditValueCodec.decode(
            kind: event.afterBitmaps.provenance, payload: event.afterBitmaps.adjective
        )
        return UnifiedAuditEntry(
            tier: .locus,
            hlc: event.hlc,
            verb: verb,
            rowID: event.rowId,
            fieldPath: event.reason ?? "",
            beforeValue: before,
            afterValue: after,
            originRowID: nil
        )
    }
}
