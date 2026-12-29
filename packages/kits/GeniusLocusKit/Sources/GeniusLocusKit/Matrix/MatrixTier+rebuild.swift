// MatrixTier+rebuild.swift
//
// The F/O/C rebuild from the audit log. The matrix tier and its
// coordinate model are described in MatrixTier.swift.

import Foundation
import SubstrateTypes
// SubstrateML is imported here to access TemporalCausalityFold,
// the canonical T-matrix engine (cookbook §6.4). Importing SubstrateML
// (algorithms) does not invert the kit layering graph.
import SubstrateML

extension MatrixTier {
    // MARK: Rebuild

    /// Rebuild the matrix tier by replaying the unified audit log in
    /// HLC order (cookbook §6 "incremental update runs on the capture
    /// path; full rebuild replays the unified audit log"). The rebuild
    /// is deterministic: replaying the same log yields a cell-equal
    /// matrix tier independent of the order entries were `merge`d into
    /// the G-Set.
    ///
    /// Only `capture` and `expunge` verbs feed F and O directly.
    /// `withdraw` is a soft delete that decrements `liveRowCount`. All other
    /// verbs, including `mutate`, are no-ops at the matrix tier.
    public static func rebuild(from log: UnifiedAuditLog) -> MatrixTier {
        var tier = MatrixTier()
        applyCaptureEntries(into: &tier, entries: log.entriesInHLCOrder())
        return tier
    }
}
