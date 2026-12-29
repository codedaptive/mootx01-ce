// GeniusLocusKit+glkEventLagPairs.swift
//
// Lag-bucketed event-pair read over the unified audit log.
//
// `glkEventLagPairs` reads the estate's in-memory UnifiedAuditLog
// and returns the entries in the exact input shape TemporalCausalityFold
// consumes: a HLC-ascending sequence of TemporalAuditEntry values, each
// carrying field-value coordinates derived from the entry's after-value.
//
// The caller (NeuronKit) passes this slice to
// `TemporalCausalityFold.fold(entries:windowMinutes:startWatermark:)`
// to produce the (antecedent, consequent, lagBucket) delta pairs that
// populate the T matrix.
//
// Conversion rules mirror MatrixTier.rebuildTemporal exactly:
//   .bitmap(v)  → "bitmap:\(v)"
//   .string(s)  → "string:\(s)"
//   .integer(v) → "integer:\(v)"
//   .bytes(b)   → "bytes:\(b.count)"
//   .null       → empty coord list (entry advances watermark, no pairs)
//
// Only capture and expunge verbs contribute field coordinates; all other
// verbs produce an empty coord list.
//
// Ordering: HLC-ascending (orderedEntries is already sorted that way).
// Within the same HLC, stability is inherited from orderedEntries sort —
// secondary sort is (rowID UUID string representation), giving deterministic
// ordering even for simultaneously-issued entries.

import Foundation
import SubstrateML
import SubstrateTypes

public extension GeniusLocusKit {

    /// Returns the estate's audit entries in the input shape
    /// `TemporalCausalityFold` consumes, filtered to `window`.
    ///
    /// The result is a HLC-ascending sequence of `TemporalAuditEntry`
    /// values, each carrying the (field, value) coordinates from the
    /// entry's after-value. Only `capture` and `expunge` verbs produce
    /// non-empty coordinate lists; all other verbs yield an empty list
    /// and advance the fold watermark without contributing to T.
    ///
    /// Pass the result directly to
    /// `TemporalCausalityFold.fold(entries:windowMinutes:startWatermark:)`
    /// to obtain the (antecedent, consequent, lagBucket) delta pairs.
    ///
    /// - Parameters:
    ///   - handle: Open estate handle.
    ///   - window: Closed date range; only entries whose HLC physicalTime
    ///     falls within `window` (converted to ms-since-epoch) are included.
    ///   - lagBuckets: Log-spaced minute boundaries for the T matrix.
    ///     Defaults to `MatrixTier.lagBuckets` ([1,2,4,8,16,32,64,128]).
    ///     The caller uses this value as the `windowMinutes` floor when
    ///     calling the fold; it does not change which entries are returned.
    ///   - allowedRowIDs: When non-nil, only audit entries whose `rowID`
    ///     is in this set contribute to the result. Pass the result of
    ///     `glkDrawerIDsForEventTimeWindow(in:window:)` to gate the fold to
    ///     drawers whose `eventTime` falls in a specific range (Option A
    ///     semantics: only drawers whose semantic event time participates in
    ///     causal pairs). Pass `nil` (the default) to include entries from
    ///     all drawers in the HLC window.
    /// - Returns: HLC-ascending `[TemporalAuditEntry]` for the window.
    /// - Throws: `.estateNotOpen` if the handle is not in the registry.
    func glkEventLagPairs(
        in handle: EstateHandle,
        window: ClosedRange<Date>,
        lagBuckets: [Int] = MatrixTier.lagBuckets,
        allowedRowIDs: Set<String>? = nil
    ) async throws -> [TemporalAuditEntry] {
        guard registry[handle] != nil else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        // `auditLog(for:)` issues a single bounded SQL query; orderedEntries
        // is sorted HLC-ascending by the SQL ORDER BY, no re-sort needed.
        // Returns an empty log for a fresh estate.
        let log = try await auditLog(for: handle)

        // Convert Date window bounds to physicalTime (ms since Unix epoch).
        // HLC.physicalTime is Int64 milliseconds since Unix epoch.
        let lowerMs = EpochMillis.from(window.lowerBound)
        let upperMs = EpochMillis.from(window.upperBound)

        return Self.eventLagPairs(
            entries: log.orderedEntries,
            lowerMs: lowerMs, upperMs: upperMs,
            allowedRowIDs: allowedRowIDs)
    }
}
