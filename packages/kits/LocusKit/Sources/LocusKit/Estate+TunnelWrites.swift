import Foundation

extension Estate {

    /// Insert a tunnel directly into the estate store.
    ///
    /// Delegates to `DrawerStore.addTunnel`. Conflicting IDs surface as
    /// `duplicateKey`. Declared `internal` so it is NOT part of the public
    /// API surface — test files reach it via `@testable import LocusKit`.
    /// The public audited insertion capability is separate; this raw seam is
    /// deliberately unavailable to MCP-layer callers.
    internal func addTunnel(_ t: Tunnel) async throws {
        try await store.addTunnel(t)
    }

    /// Insert a tunnel with its capture audit in the store's serializable
    /// transaction (LOCUSKIT_SPEC I-8, § 5, Audited tunnel insert and unretire). Returns the endpoint-stamped
    /// stored tunnel. This public audited capability does not convert raw
    /// insert, review or conflict-proposal filing into audited operations.
    public func addTunnelAudited(_ tunnel: Tunnel, changedBy: String, now: Date) async throws -> Tunnel {
        try await store.addTunnelAudited(tunnel, changedBy: changedBy, now: now)
    }

    /// File one selected contradiction proposal as the store's one-element
    /// serializable batch, using the caller's `now` (LOCUSKIT_SPEC § 5).
    public func fileAtomicConflictProposal(
        _ request: AtomicConflictProposalRequest, now: Date
    ) async throws -> AtomicConflictProposalOutcome {
        try await store.fileAtomicConflictProposal(request, now: now)
    }

    /// File selected contradiction proposals in order through the store's
    /// all-or-nothing serializable boundary (LOCUSKIT_SPEC § 5). The first
    /// stale request names its index and rolls back the whole batch; storage
    /// errors propagate. Empty input opens no transaction. Created edges and
    /// observer finish share the caller's `now`; replays keep their stored clock.
    public func fileAtomicConflictProposals(
        _ requests: [AtomicConflictProposalRequest], now: Date
    ) async throws -> AtomicConflictProposalBatchOutcome {
        try await store.fileAtomicConflictProposals(requests, now: now)
    }

    /// Fetch one tunnel by id (nil when absent). Read-only estate-level
    /// pass-through over `DrawerStore.getTunnel` — the GLK review-ladder
    /// verbs (endorse/object) read the current bitmap and ext ledger
    /// through this before stamping.
    public func getTunnel(id: String) async throws -> Tunnel? {
        try await store.getTunnel(id: id)
    }

    /// Persist a review-ladder state change (operational bitmap + ext
    /// review ledger) in one update. Estate-level surface over
    /// `DrawerStore.stampTunnelReview` — the write primitive behind the
    /// GLK endorsement verbs. LocusKit owns the column; GLK owns the
    /// review policy.
    ///
    /// - Throws: `tunnelNotFound` if no tunnel with `tunnelId` exists;
    ///           `tunnelNoLongerProposed` if the tunnel has left `.proposed`
    ///           lifecycle since the caller's last read (an optimistic-
    ///           concurrency guard).
    public func stampTunnelReview(
        id tunnelId: String, operationalBitmap: Int64, ext: String?
    ) async throws {
        try await store.stampTunnelReview(
            id: tunnelId, operationalBitmap: operationalBitmap, ext: ext)
    }

    /// Flip bit 13 of `operationalBitmap` to retire a tunnel.
    ///
    /// Throws `LocusKitError.tunnelNotFound` if no non-tombstoned tunnel exists for
    /// `tunnelId`. Delegates to `DrawerStore.retireTunnel(id:changedBy:now:)`.
    public func retireTunnel(id tunnelId: String, changedBy: String, now: Date) async throws {
        try await store.retireTunnel(id: tunnelId, changedBy: changedBy, now: now)
    }

    /// Clear bit 13 of `operationalBitmap` to un-retire a tunnel.
    ///
    /// Reverses a prior `retireTunnel` without auditing. Lifecycle and tombstone
    /// are untouched. Throws `LocusKitError.tunnelNotFound` if no tunnel exists
    /// for `tunnelId`, including tombstoned rows in the lookup. Delegates to
    /// `DrawerStore.unretireTunnel(id:changedBy:now:)`.
    public func unretireTunnel(id tunnelId: String, changedBy: String, now: Date) async throws {
        try await store.unretireTunnel(id: tunnelId, changedBy: changedBy, now: now)
    }

    /// Clear only retirement bit 13 with a mutate audit in the store's
    /// serializable transaction (LOCUSKIT_SPEC I-8, § 5, Audited tunnel insert and unretire). Missing or
    /// tombstoned tunnels throw `tunnelNotFound`; already-clear tunnels are
    /// returned unchanged without a write or event.
    public func unretireTunnelAudited(id: String, changedBy: String, now: Date) async throws -> Tunnel {
        try await store.unretireTunnelAudited(id: id, changedBy: changedBy, now: now)
    }
}
