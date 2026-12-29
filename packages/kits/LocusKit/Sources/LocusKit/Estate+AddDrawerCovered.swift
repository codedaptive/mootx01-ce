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
    // MARK: - add-coverage chokepoint (§11.5 Option B)

    /// Capture a materialized drawer with implicit predecessor selection,
    /// then apply container coverage. Delegates to `captureDrawerCovered`:
    /// the source capture commits in its own transaction first, and coverage
    /// (`containerFP.orIn`) runs after the commit, so a coverage error is
    /// thrown to the caller without rolling back the committed source writes.
    func addDrawerCovered(_ drawer: Drawer, now: Date) async throws {
        _ = try await captureDrawerCovered(DrawerStore.CaptureInput(drawer: drawer), now: now)
    }

    /// Commit a prepared capture, then apply coverage to its resolved drawer.
    ///
    /// The ONE sanctioned path to add a drawer inside the verb layer.
    /// Sequentially pairs `DrawerStore.captureDrawer` and
    /// `ContainerFingerprintStore.orIn` (no shared transaction; a node-name read awaits between them)
    /// so the per-container OR aggregate is always maintained. This structural
    /// chokepoint makes add-coverage impossible to skip: verb code that adds a
    /// drawer through the store calls this method, not `store.addDrawer` or
    /// `store.captureDrawer` directly.
    ///
    /// `DrawerStore.addDrawer` and `captureDrawer` are restricted to `internal`
    /// access so they are not the obvious entry point for verb code. Callers
    /// inside the package that legitimately bypass this (tests that seed
    /// drawers to exercise the backfill path, or DrawerStore unit tests) call
    /// `store.addDrawer` through `@testable import LocusKit` and skip the
    /// fingerprint update.
    ///
    /// The clear-side (withdraw / bit-off) is intentionally a no-op
    /// everywhere — stale set bits are a harmless over-approximation
    /// (spec § 11.5 / ContainerFingerprintStore header). Tightening is
    /// done by `containerFP.rebuildAll` at estate open.
    ///
    /// Internal rather than private so `capture` (Estate+capture.swift) and
    /// `addDrawerCovered` above can call it. Access stays module-internal; no
    /// public API change.
    internal func captureDrawerCovered(
        _ input: DrawerStore.CaptureInput, now: Date
    ) async throws -> Drawer {
        let drawer = try await store.captureDrawer(input, now: now)
        // Resolve wing/room display names from the node tree for the
        // container fingerprint aggregate.
        let names = try await store.resolveNodeNames(
            parentNodeIds: [drawer.parentNodeId])
        let resolved = names[drawer.parentNodeId] ?? (wing: "", room: "")
        try await containerFP.orIn(
            wing: resolved.wing, room: resolved.room,
            adjective: drawer.adjectiveBitmap,
            operational: drawer.operationalBitmap,
            provenance: drawer.provenance,
            now: now)
        // NT-L3: the Merkle rollup is NOT done inline here — per-drawer rollup is
        // O(room) per write → O(N²) for a bulk import and pegs the CPU on the
        // write path. This method only omits the inline rollup; enqueuing the
        // rollup work (for streaming captures or bulk-import paths) is the
        // responsibility of the callers above this chokepoint, not this method.
        // The O(N) full-tree pass is `recomputeAllMerkleRoots`.
        return drawer
    }
}
