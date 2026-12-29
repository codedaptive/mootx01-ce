// Over 150 lines: bridge(_:) is one function under the file header; splitting its body would be a logic change.
// AuditBridge.swift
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

/// Bridges `SubstrateTypes.AuditEvent` → `[UnifiedAuditEntry]` (.locus tier).
enum AuditBridge {

    /// Convert one substrate audit event into the unified-log entries
    /// it represents. One entry is emitted per column that changed
    /// (or all three columns when the event is a capture and
    /// `beforeBitmaps` is nil).
    ///
    /// Field mapping per emitted entry:
    ///   - tier:        `.locus`
    ///   - hlc:         the event's HLC, verbatim
    ///   - verb:        mapped from `event.verb` (string) to
    ///                  `UnifiedAuditVerb` (enum); unknown verbs
    ///                  collapse to `.mutate`
    ///   - rowID:       `event.rowId` (already a UUID)
    ///   - fieldPath:   one of `"adjective"` / `"operational"` /
    ///                  `"provenance"` — the column this entry
    ///                  describes
    ///   - beforeValue: `.bitmap(UInt64(bitPattern:))` of the column's
    ///                  prior value, or `.null` when the event is a
    ///                  capture (no prior state)
    ///   - afterValue:  `.bitmap(UInt64(bitPattern:))` of the column's
    ///                  new value
    ///   - originRowID: nil (no derived-mutation provenance yet)
    static func bridge(_ event: AuditEvent) -> [UnifiedAuditEntry] {
        let unifiedVerb = verb(for: event.verb)

        // Synthetic verbs (grant lifecycle, sensitivity-unlock) are not
        // drawer mutations — they have no `adjective`/`operational`/
        // `provenance` bitmap columns to diff and no lattice anchor to
        // track. The per-column diff path below does not apply; route
        // them through the dedicated single-entry path instead.
        if Self.syntheticVerbs.contains(unifiedVerb) {
            return [Self.syntheticEntry(for: event, verb: unifiedVerb)]
        }

        let after = event.afterBitmaps
        let before = event.beforeBitmaps  // nil for capture

        // For each of the three columns, decide whether to emit an
        // entry. On capture (before == nil) all three change. On a
        // mutator, only the column whose value differs.
        var entries: [UnifiedAuditEntry] = []
        for (name, afterVal, beforeVal) in [
            ("adjective",   after.adjective,   before?.adjective),
            ("operational", after.operational, before?.operational),
            ("provenance",  after.provenance,  before?.provenance),
        ] {
            if let beforeVal, beforeVal == afterVal {
                continue
            }
            let beforeValue: UnifiedAuditValue
            if let beforeVal {
                beforeValue = .bitmap(UInt64(bitPattern: beforeVal))
            } else {
                beforeValue = .null
            }
            entries.append(UnifiedAuditEntry(
                tier: .locus,
                hlc: event.hlc,
                verb: unifiedVerb,
                rowID: event.rowId,
                fieldPath: name,
                beforeValue: beforeValue,
                afterValue: .bitmap(UInt64(bitPattern: afterVal)),
                originRowID: nil
            ))
        }

        // Lattice anchor (the FDC zone) feeds the diffusion zone / topic-trajectory
        // motion model. The anchor is carried on the event (before/after), so
        // bridging it through gives the UnifiedAuditLog the zone time-series.
        // Emit on capture (no prior anchor) and whenever a reanchor changes it;
        // a mutate that leaves the anchor unchanged emits nothing here. The value
        // is .integer of the UInt64 UDC code (bit-preserving round trip).
        let afterAnchor = event.afterLatticeAnchor.udcCode
        let beforeAnchor = event.beforeLatticeAnchor?.udcCode
        if beforeAnchor != afterAnchor {
            entries.append(UnifiedAuditEntry(
                tier: .locus,
                hlc: event.hlc,
                verb: unifiedVerb,
                rowID: event.rowId,
                fieldPath: "latticeAnchor",
                beforeValue: beforeAnchor.map { .integer(Int64(bitPattern: $0)) } ?? .null,
                afterValue: .integer(Int64(bitPattern: afterAnchor)),
                originRowID: nil
            ))
        }

        // Q-ID pointer → its own O/T coordinate. The UDC code alone collapses
        // to a uniform class ("Knowledge") for most prose, so co-occurrence and
        // temporal causality gain no per-content structure from it. The Q-ID is
        // the varied per-content concept the FDC classifier resolved, so emit it
        // as a distinct coordinate. Gated on a non-null Q-ID (pointer != 0) so
        // content without a resolved concept adds no uniform-zero coordinate.
        let afterQid = event.afterLatticeAnchor.qidPointer
        let beforeQid = event.beforeLatticeAnchor?.qidPointer
        if beforeQid != afterQid && (afterQid != 0 || (beforeQid ?? 0) != 0) {
            entries.append(UnifiedAuditEntry(
                tier: .locus,
                hlc: event.hlc,
                verb: unifiedVerb,
                rowID: event.rowId,
                fieldPath: "wikidataQID",
                beforeValue: (beforeQid ?? 0) != 0
                    ? .integer(Int64(bitPattern: beforeQid!)) : .null,
                afterValue: afterQid != 0
                    ? .integer(Int64(bitPattern: afterQid)) : .null,
                originRowID: nil
            ))
        }
        return entries
    }
}
