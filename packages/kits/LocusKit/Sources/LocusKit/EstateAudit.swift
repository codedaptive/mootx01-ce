import Foundation
import SubstrateML
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

/// Estate audit and history API. Per spec § 7.8.7.
///
/// Two methods sit on `Estate` here: `auditTrail`, the sealed audit events of one
/// row, and `bitmapState`, a historical bitmap reconstruction. Both are
/// async-throws to match the rest of the verb surface and to keep `DrawerStore`
/// access inside the actor's isolation boundary.
///
/// `bitmapState` delegates to `AuditLogFold.projectStateAt`
/// (the substrate primitive) to reconstruct the bitmap state at a
/// given HLC. The projection folds events at or before `asOf` in
/// HLC order, producing the `(adjective, operational, provenance)`
/// snapshot from the genesis capture event forward.
public extension Estate {

    // MARK: - auditTrail

    /// The row's audit history: its sealed audit events in HLC order (single-maker
    /// HLC and event integrity: the audit log is the source of truth; events are
    /// snapshots, not deltas). The first event is the genesis capture. Each later
    /// gated mutation, such as `withdraw`, appends one more.
    ///
    /// - Parameter rowID: the drawer's stable id (a UUID).
    /// - Returns: the row's audit events in HLC order.
    ///
    /// There is no cross-row wall-clock window form (`auditTrail(since:until:)`):
    /// a wall-clock range is not a fold or ordering axis in the HLC model (§11).
    func auditTrail(rowID: RowID) async throws -> [AuditEvent] {
        let rowUuid = try DrawerStore.requireUuid(rowID, label: "rowID")
        return try await store.auditEventsForRow(rowUuid)
    }

    // MARK: - bitmapState

    /// Reconstruct the bitmap state of a row at a specific HLC.
    ///
    /// Folds the row's audit log via `AuditLogFold.projectStateAt`
    /// (cookbook § 5.3): events at or before `asOf` are replayed in
    /// HLC order starting from the genesis capture event, producing
    /// the projected `(adjective, operational, provenance)` snapshot.
    /// State is keyed on HLC, not wall-clock
    /// (single-maker HLC and event integrity: wall-clock is not a
    /// fold axis).
    ///
    /// All three bitmap columns are reconstructed from the same fold
    /// because each `AuditEvent` carries the after-snapshot for all
    /// columns; the audit log is a single sequence per row, not a
    /// per-column partition.
    ///
    /// - Parameters:
    ///   - rowID: the drawer's stable id.
    ///   - asOf: the HLC at which to reconstruct state.
    /// - Returns: a `BitmapState` snapshot at `asOf`.
    /// - Throws: `LocusKitError.drawerNotFound` when the row has no
    ///   events at or before `asOf` (it did not exist yet at that
    ///   point — the genesis capture event is the earliest fact in
    ///   the log).
    func bitmapState(rowID: RowID, asOf: HLC) async throws -> BitmapState {
        // State is reconstructed by folding the audit log in HLC order
        // (single-maker HLC and event integrity: state evolves in ingest-HLC
        // order; wall-clock is not a fold axis, §11 rejected dual-clock
        // projection). The fold is AuditLogFold.projectStateAt, the substrate primitive.
        let rowUuid = try DrawerStore.requireUuid(rowID, label: "rowID")
        let events = try await store.auditEventsForRow(rowUuid)
        guard let projected = AuditLogFold.projectStateAt(
            rowId: rowUuid, nounType: .drawer, events: events, asOf: asOf)
        else {
            // No events at or before `asOf` — the row did not exist yet.
            throw LocusKitError.drawerNotFound(id: rowID)
        }
        return BitmapState(
            rowID: rowID, asOf: asOf,
            adjectiveBitmap: projected.adjectiveBitmap,
            operationalBitmap: projected.operationalBitmap,
            provenanceBitmap: projected.provenanceBitmap
        )
    }

}
