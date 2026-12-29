import EngramLib
import Foundation
import IntellectusLib
import PersistenceKit
import SubstrateML
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

public extension Estate {
    /// Reanchor a drawer to a different room, wing, and/or lattice position.
    ///
    /// Moves the row's placement: `toRoom` and `toWing` resolve the target room
    /// and wing nodes and update `parent_node_id` via `DrawerStore.reanchorGated`;
    /// `toLattice` updates `udcCode`, `udcFacets`, `wikidataQID`, and
    /// `wikidataQidsSecondary`. At least
    /// one of the three must be supplied (belt-and-suspenders guard; the
    /// primary empty check is GLK's `VerbError.emptyReanchor` boundary
    /// before dispatch). An absent row throws `drawerNotFound`.
    ///
    /// The placement change is persisted via `DrawerStore.reanchorGated`,
    /// which reads the current row in a transaction, admits a `.mutate`
    /// event through `AuditGate.admit` (a self-loop on each Cluster-A state:
    /// active, pending, contested and accepted; other states are refused),
    /// carrying the anchor delta in `priorLatticeAnchor` / `afterLatticeAnchor`,
    /// and writes the updated columns + the sealed audit event atomically.
    /// The row's three bitmaps (adjective, operational, provenance) are left
    /// unchanged.
    ///
    /// - Parameters:
    ///   - rowID: the drawer's `id`.
    ///   - toRoom: optional new room name.
    ///   - toLattice: optional new lattice anchor.
    ///   - now: the instant the verb stamps on the placement write and its
    ///     audit event.
    func reanchor(
        rowID: RowID,
        toRoom: RoomID? = nil,
        toWing: String? = nil,
        toLattice: LatticeAnchor? = nil,
        now: Date
    ) async throws {
        guard toRoom != nil || toWing != nil || toLattice != nil else {
            throw LocusKitError.invalidContent(
                "reanchor requires toRoom, toWing, or toLattice"
            )
        }
        // Wing non-empty invariant: when toWing is supplied it must be
        // non-empty. An empty wing string would create a nameless wing
        // node and violate the same invariant the capture path enforces.
        // Mirror the capture-path guard so move_memory cannot produce an
        // estate state that capture would refuse to create.
        if let w = toWing, w.trimmingCharacters(in: .whitespaces).isEmpty {
            throw LocusKitError.invalidContent(
                "reanchor: toWing must not be empty or whitespace-only"
            )
        }
        // Room non-empty invariant: mirror the capture-path guard (see
        // Estate+capture.swift's capture() `room must not be empty`). An empty room is the
        // ContainerFingerprintStore wing-rollup sentinel and is excluded from
        // roomLevelEntries — a drawer reanchored to "" is skipped by pruned
        // recall paths (hidden from recall). reanchor must not produce estate
        // state capture would refuse.
        if let r = toRoom, r.isEmpty {
            throw LocusKitError.invalidContent("reanchor: toRoom must not be empty")
        }
        // UDC non-empty invariant (spec I-5): mirror the capture-path guard.
        // An empty lattice code poisons lattice/audit placement state.
        if let l = toLattice, l.udcCode.isEmpty {
            throw LocusKitError.invalidContent(
                "reanchor: toLattice.udcCode must not be empty (spec I-5)")
        }
        guard try await store.getDrawer(id: rowID) != nil else {
            throw LocusKitError.drawerNotFound(id: rowID)
        }
        let changedBy = (try? await store.readManifest().ownerIdentifier) ?? ""
        try await store.reanchorGated(
            drawerId: rowID,
            toRoom: toRoom,
            toWing: toWing,
            toLattice: toLattice,
            changedBy: changedBy.isEmpty ? "estate" : changedBy,
            reason: "reanchored via Estate.reanchor",
            now: now
        )
    }

    /// Update a drawer's lattice anchor with a deterministic timestamp.
    ///
    /// The enrichment-completion analogue of `reanchor`: the caller (the
    /// Q-ID-completion acceptance path) supplies the new anchor — typically
    /// the drawer's existing anchor with a resolved `wikidataQID` filled in —
    /// and an explicit `now`, so the anchor write is deterministic per the
    /// CLAUDE.md no-`Date()`-in-engines rule. Writes the anchor delta and an
    /// audit row atomically via `DrawerStore.reanchorGated`.
    ///
    /// - Parameters:
    ///   - rowID: the drawer whose anchor to update.
    ///   - toLattice: the new lattice anchor (with the resolved Q-ID).
    ///   - changedBy: audit provenance — the agent driving the update.
    ///   - reason: audit reason recorded with the anchor mutation.
    ///   - now: deterministic write timestamp.
    /// - Throws: `LocusKitError.drawerNotFound` if the row is absent.
    func reanchorAnchor(
        rowID: RowID,
        toLattice: LatticeAnchor,
        changedBy: String,
        reason: String = "anchor Q-ID resolved via enrichment-proposal acceptance",
        now: Date,
        validation: (@Sendable (StorageRow, any RowStore) async throws -> Bool)? = nil
    ) async throws {
        guard try await store.getDrawer(id: rowID) != nil else {
            throw LocusKitError.drawerNotFound(id: rowID)
        }
        try await store.reanchorGated(
            drawerId: rowID,
            toRoom: nil,
            toLattice: toLattice,
            changedBy: changedBy,
            reason: reason,
            now: now,
            validation: validation
        )
    }
}
