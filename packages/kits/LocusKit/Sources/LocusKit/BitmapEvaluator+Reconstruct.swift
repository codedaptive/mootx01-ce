import Foundation
import SubstrateML
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

extension BitmapEvaluator {
    // MARK: - Historical reconstruction (cookbook § 5.3)

    /// Reconstruct a row's full bitmap state as of `asOf` (HLC) by
    /// folding the row's audit log via
    /// `AuditLogFold.projectStateAt`. Returns nil when the row has no
    /// events at or before `asOf` (it did not exist yet at that point
    /// — the genesis capture event is the earliest fact in the log).
    static func reconstructAt(
        rowID: String,
        asOf: HLC,
        store: DrawerStore
    ) async throws -> ProjectedRowState? {
        let rowUuid = try DrawerStore.requireUuid(rowID, label: "rowID")
        let events = try await store.auditEventsForRow(rowUuid)
        return AuditLogFold.projectStateAt(
            rowId: rowUuid, nounType: .drawer, events: events, asOf: asOf)
    }
}
