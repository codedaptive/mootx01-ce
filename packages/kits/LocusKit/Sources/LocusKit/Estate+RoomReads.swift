import Foundation

extension Estate {

    /// Every room-level container fingerprint (room non-empty) with its
    /// bitwise-OR aggregate over the container's active drawers. Delegates to
    /// the estate's `ContainerFingerprintStore.roomLevelEntries()`.
    ///
    /// The maintenance daemon's fingerprint-drift signal reads these through
    /// GLK as the live per-scope fingerprint (B-1 — NeuronKit never touches
    /// the store). No drawer scan happens: the OR aggregates are read straight
    /// from the `container_fingerprints` table the recall pruner maintains.
    public func roomLevelFingerprints() async throws
        -> [(wing: String, room: String, fingerprint: ContainerFingerprint)] {
        try await containerFP.roomLevelEntries()
    }

    /// All non-tombstoned drawers in a room, in the room read's order:
    /// `eventTime`, `content`, then `id` compared case-insensitively.
    ///
    /// Used by `distillItemsSweep` (GeniusLocusKit) to load drawers for
    /// rooms that survived the `operationalAND` skip-gate: rooms where
    /// `(operationalAND & (1<<19)) == (1<<19)` are skipped entirely; for
    /// surviving rooms this call loads all candidates in one indexed query.
    ///
    /// Returns an empty array when the room node does not exist.
    /// Delegates to `store.drawersIn(wing:room:)`.
    public func drawersIn(wing: String, room: String) async throws -> [Drawer] {
        try await store.drawersIn(wing: wing, room: room)
    }

    /// Every live drawer under `wing` (its rooms and the chests under them)
    /// in one indexed query. Delegates to `store.drawersIn(wing:)`. The wing
    /// lexicon cohort (GeniusLocusKit) reads a wing through this rather than
    /// paging the whole estate once per wing.
    public func drawersIn(wing: String) async throws -> [Drawer] {
        try await store.drawersIn(wing: wing)
    }

    /// Enumerate rooms, optionally restricted to one wing.
    ///
    /// When `wing` is nil, returns every non-tombstoned room across all wings,
    /// sorted by `"wing\0room"`. When `wing` is non-nil, returns only rooms in
    /// that wing. Delegates to `store.listRooms(in:)`.
    ///
    /// Used by the community-daemon capture endpoint to derive the set of valid
    /// `CaptureDestination` values from the current canonical estate state.
    public func listRooms(in wing: String? = nil) async throws -> [RoomSummary] {
        try await store.listRooms(in: wing)
    }
}
