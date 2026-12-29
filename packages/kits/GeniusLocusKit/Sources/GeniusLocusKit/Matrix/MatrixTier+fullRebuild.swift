// MatrixTier+fullRebuild.swift
//
// The F/O/C/T rebuild in one call. The matrix tier and its
// coordinate model are described in MatrixTier.swift.

import Foundation
import SubstrateTypes
// SubstrateML is imported here to access TemporalCausalityFold,
// the canonical T-matrix engine (cookbook §6.4). Importing SubstrateML
// (algorithms) does not invert the kit layering graph.
import SubstrateML

extension MatrixTier {
    // MARK: - fullRebuild

    /// Rebuild F, O, C, AND T from the unified audit log in a single call.
    ///
    /// Combines `rebuild(from:)` (which populates F, O, C, liveRowCount,
    /// lastHLC) with `rebuildTemporal(from:)` (which populates T and
    /// temporalWatermarkHLC) into one tier. Use this method when a complete
    /// matrix rebuild is required, for example after hydrating an estate from
    /// durable storage. F/O/C derive from individual rows while T crosses pairs
    /// of rows at different times, so one pass cannot build all four.
    ///
    /// This method lives inside the `MatrixTier` type because merging T into
    /// an F/O/C tier requires writing `internal(set)` stored properties
    /// (`temporalCausality`, `temporalWatermarkHLC`) that are not writable
    /// from outside the module. The merge is safe: `addT` accumulates counts
    /// rather than replacing them, preserving the invariant that each entry
    /// is counted exactly once.
    ///
    /// The result equals calling `rebuild` and `rebuildTemporal` separately and
    /// combining their outputs.
    public static func fullRebuild(
        from log: UnifiedAuditLog,
        eventTimes: [UUID: Int64] = [:]
    ) -> MatrixTier {
        var tier = rebuild(from: log)

        // Keys off eventTime; the map is empty for streaming/conformance (eventTime == captureTime).
        let tTier = rebuildTemporal(from: log, eventTimes: eventTimes)

        // Merge T entries. addT is an internal mutating method on the same type, so
        // `tier` (a var inside this static func) accepts the mutation.
        for (key, count) in tTier.temporalCausality {
            tier.addT(key: key, delta: count)
        }
        tier.temporalWatermarkHLC = tTier.temporalWatermarkHLC
        return tier
    }
}
