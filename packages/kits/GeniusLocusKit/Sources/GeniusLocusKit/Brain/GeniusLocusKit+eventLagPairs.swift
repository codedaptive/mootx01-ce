import Foundation
import SubstrateML
import SubstrateTypes

public extension GeniusLocusKit {

    /// Pure core of `glkEventLagPairs`: window filter + field-coordinate
    /// mapping over an already-loaded, HLC-ascending entry list. Separated
    /// from the estate-loading wrapper so tests can drive the seam directly
    /// without an estate round-trip.
    internal static func eventLagPairs(
        entries: [UnifiedAuditEntry],
        lowerMs: Int64,
        upperMs: Int64,
        allowedRowIDs: Set<String>? = nil
    ) -> [TemporalAuditEntry] {
        // `entries` is sorted HLC-ascending (physicalTime ASC,
        // then logicalCount ASC, then nodeID ASC) — SQL ORDER BY preserved.
        let temporalEntries: [TemporalAuditEntry] = entries
            .filter { entry in
                // HLC window gate: retain entries whose ingest clock falls
                // within the requested window.
                guard entry.hlc.physicalTime >= lowerMs &&
                      entry.hlc.physicalTime <= upperMs else { return false }
                // Drawer-level eventTime gate (Option A): when allowedRowIDs is
                // provided, only entries from those drawers participate. Callers
                // that do not supply the parameter get all-drawers behaviour.
                if let allowed = allowedRowIDs {
                    // Drawer.id is a String; UnifiedAuditEntry.rowID is a UUID.
                    // Compare lowercased UUID strings for consistency.
                    return allowed.contains(entry.rowID.uuidString.lowercased())
                }
                return true
            }
            .map { entry in
                // Only capture and expunge verbs contribute field coordinates
                // to the T matrix. Other verbs (recall, mutate, etc.) advance
                // the watermark but produce no causal pairs.
                guard entry.verb == .capture || entry.verb == .expunge else {
                    return TemporalAuditEntry(hlc: entry.hlc, fieldCoords: [])
                }
                let coords: [TemporalFieldCoord]
                switch entry.afterValue {
                case .bitmap(let v):
                    // Full bitmap as one coordinate — mirrors MatrixTier.rebuildTemporal.
                    coords = [TemporalFieldCoord(
                        fieldPath: entry.fieldPath,
                        valueRepr: "bitmap:\(v)")]
                case .string(let s):
                    coords = [TemporalFieldCoord(
                        fieldPath: entry.fieldPath,
                        valueRepr: "string:\(s)")]
                case .integer(let v):
                    coords = [TemporalFieldCoord(
                        fieldPath: entry.fieldPath,
                        valueRepr: "integer:\(v)")]
                case .bytes(let b):
                    // Byte payloads contribute a size-only coord; raw bytes are
                    // not used as T-matrix coordinates (too high-cardinality).
                    coords = [TemporalFieldCoord(
                        fieldPath: entry.fieldPath,
                        valueRepr: "bytes:\(b.count)")]
                case .null:
                    // Null after-value: the entry advances the watermark but
                    // contributes no coordinate to any pair.
                    coords = []
                }
                return TemporalAuditEntry(hlc: entry.hlc, fieldCoords: coords)
            }

        return temporalEntries
    }
}
