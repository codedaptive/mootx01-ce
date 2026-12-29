// AuditBridge+verb.swift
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
    /// Map the substrate's free-form verb string onto the unified
    /// log's verb enum. Unknown verbs collapse to `.mutate` (the safe
    /// default for "a bitmap changed").
    ///
    /// "tombstone" is the RowVerb the AuditGate seals for an expunge
    /// (RowVerb.tombstone.rawValue == "tombstone"). It maps to
    /// `.expunge` because that is the ARIA-level verb the operation
    /// represents. The substrate uses the lower-level automaton term;
    /// the unified log uses the ARIA noun–verb vocabulary.
    ///
    /// "expungeOrphan" is written by `DrawerStore.sealExpungeOrphanAudit`
    /// when the storage half of an expunge succeeded but the cross-kit
    /// vector delete (step 2) failed. It also maps to `.expunge` so
    /// audit projection consumers see the storage-level expunge in both
    /// the success and orphan cases. Consumers that need to distinguish
    /// a clean expunge from a partial one must read the substrate audit
    /// trail directly (the verb string is preserved there as-is).
    static func verb(for s: String) -> UnifiedAuditVerb {
        switch s {
        case "capture":           return .capture
        case "withdraw":          return .withdraw
        case "tombstone":         return .expunge   // AuditGate seals expunge as RowVerb.tombstone
        case "expungeOrphan":     return .expunge   // cross-kit delete failed; storage half succeeded
        case "expunge":           return .expunge   // direct verb string; the current gate does not write it
        case "reanchor":          return .reanchor
        case "learn":             return .learn
        case "propose":           return .propose
        case "associate":         return .associate
        case "migrate":           return .migrate
        case "dreamCompact":      return .dreamCompact
        // Grant-lifecycle verbs written by `GeniusLocusKit.appendGrantAuditEntry`
        // and sensitivity-unlock verbs written by
        // `GeniusLocusKit.appendSensitivityAuditEntry` both write their
        // case name verbatim as `AuditEvent.verb` (UnifiedAuditVerb has no
        // custom rawValues, so `verb.rawValue == "grantIssued"` etc.).
        // These six cases are the read-back counterpart to those writes.
        case "grantIssued":                return .grantIssued
        case "grantRevoked":               return .grantRevoked
        case "sensitivityGrantIssued":     return .sensitivityGrantIssued
        case "sensitivityGrantDenied":     return .sensitivityGrantDenied
        case "sensitivityGrantRevoked":    return .sensitivityGrantRevoked
        case "sensitivityReadUnderGrant":  return .sensitivityReadUnderGrant
        // Informational markers (encodeComplete, dreamStart, dreamEnd) reach
        // this default deliberately. They
        // carry before == after bitmaps, so the column-diff loop in `bridge(_:)` emits
        // ZERO UnifiedAuditEntry values for them — intentional isolation from
        // the matrix/enrichment pipeline. Their payload lives in the estate
        // audit table's reason column, read by the C3 timing derivation, not
        // by this bridge.
        default:                  return .mutate
        }
    }
}
