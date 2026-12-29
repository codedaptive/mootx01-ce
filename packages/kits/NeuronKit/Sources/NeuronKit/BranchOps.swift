// BranchOps.swift
//
// Thin NeuronKit wrappers over the GeniusLocusKit actor's COW branch
// verbs (NEURONKIT_SPEC I-15). NeuronKit owns no branch state — it
// never stores (spec B-1); it forwards to the GLK actor, which is the
// mechanical layer that holds the branch registry and substrate.
// Keeping these as one-line forwards is deliberate: the substrate's
// invariants (parent never modified — I-15/C-10) live in GLK, and a
// fatter wrapper here would be a second place those guarantees could
// drift from.

import Foundation
import GeniusLocusKit

public extension NeuronKit {

    /// Derive a COW branch of `estate`.
    /// Forwards the caller's `now` unchanged to
    /// `GeniusLocusKit.glkDeriveBranch` at the GLK boundary. The parent
    /// is never modified (spec I-15 / C-10) — the guarantee lives in the
    /// substrate, not in this wrapper.
    ///
    /// - Parameter now: The snapshot filing instant; each copied row keeps its source `eventTime`.
    /// - Returns: an active `BranchHandle` with `lineageDepth == 1`.
    static func deriveBranch(
        name: String,
        from estate: EstateHandle,
        in kit: GeniusLocusKit,
        now: Date
    ) async throws -> any BranchHandle {
        try await kit.glkDeriveBranch(name: name, from: estate, now: now)
    }

    /// Promote `branch` into `estate`, transitioning it to `.won`.
    /// Forwards the caller's `now` unchanged to
    /// `GeniusLocusKit.glkPromoteBranch` at the GLK boundary.
    static func promoteBranch(
        _ branch: any BranchHandle,
        replacing estate: EstateHandle,
        in kit: GeniusLocusKit,
        now: Date
    ) async throws {
        try await kit.glkPromoteBranch(branch, replacing: estate, now: now)
    }

    /// Cherry-pick `drawerIDs` from `branch` into `estate`.
    /// Forwards the caller's `now` unchanged to
    /// `GeniusLocusKit.glkMergeDrawers` at the GLK boundary.
    ///
    /// - Returns: a `MergeReport` whose `merged` lists the requested IDs
    ///   that were present in the branch; absent IDs land in `skipped`.
    @discardableResult
    static func mergeDrawers(
        _ drawerIDs: [DrawerID],
        from branch: any BranchHandle,
        into estate: EstateHandle,
        in kit: GeniusLocusKit,
        now: Date
    ) async throws -> MergeReport {
        try await kit.glkMergeDrawers(drawerIDs, from: branch, into: estate, now: now)
    }
}
