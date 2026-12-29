// SyntheticAuditValueCodec.swift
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

/// Encodes a `UnifiedAuditValue` into the `(kind, payload)` Int64 pair
/// carried in a synthetic (grant-lifecycle / sensitivity-unlock)
/// `AuditEvent`'s bitmap slot, and decodes it back.
///
/// Synthetic entries have no natural three-column bitmap to persist
/// through — `appendGrantAuditEntry` (GeniusLocusKit+GrantSurface.swift) and
/// `appendSensitivityAuditEntry` (GeniusLocusKit+appendSensitivityAuditEntry.swift) repurpose
/// the `adjective` slot as the raw payload and the `provenance` slot as a
/// type discriminant (`operational` is left `0`, unused). Only `.null`,
/// `.bitmap`, and `.integer` are supported — the only cases either call
/// site ever constructs (grant active-bit transitions and sensitivity
/// expiry epoch-ms timestamps). `.string` / `.bytes` cannot fit an Int64
/// slot and degrade to `.null` on encode; no current caller passes them
/// to a synthetic append.
enum SyntheticAuditValueCodec {
    static func encode(_ value: UnifiedAuditValue) -> (kind: Int64, payload: Int64) {
        switch value {
        case .null:
            return (0, 0)
        case .bitmap(let v):
            return (1, Int64(bitPattern: v))
        case .integer(let v):
            return (2, v)
        case .string, .bytes:
            assertionFailure(
                "SyntheticAuditValueCodec: .string/.bytes cannot be encoded into a synthetic audit event's Int64 slot"
            )
            return (0, 0)
        }
    }

    static func decode(kind: Int64, payload: Int64) -> UnifiedAuditValue {
        switch kind {
        case 1: return .bitmap(UInt64(bitPattern: payload))
        case 2: return .integer(payload)
        default: return .null
        }
    }
}
