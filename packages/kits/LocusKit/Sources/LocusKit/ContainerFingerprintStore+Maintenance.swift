import Foundation
import PersistenceKit
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

extension ContainerFingerprintStore {
    // MARK: - Incremental maintenance

    /// OR one drawer's bitmaps into its room-level and wing-level rows,
    /// and AND the operational bitmap into the operationalAND column.
    ///
    /// Called on every capture (new drawer, bit 19 clear). Bit 19 has no
    /// writer, so the AND aggregate only ever lowers it:
    /// - Capture (bit 19 = 0): ANDs 0 into operationalAND → lowers bit 19
    ///   in the AND (safe; the room is never skipped by an AND-check).
    /// - A row with bit 19 = 1: ANDs 1 → no change to bit 19 in the AND;
    ///   only rebuildAll can raise it (correct by invariant).
    ///
    /// Clear paths on tombstoned drawers need no fingerprint update (sweep
    /// excludes tombstoned rows). Clear paths on live drawers (in-place
    /// edits) must call `andInOperational` directly; see that method.
    public func orIn(wing: String, room: String,
                     adjective: Int64, operational: Int64, provenance: Int64,
                     now: Date) async throws {
        // operationalAnd: pass the actual operational bitmap so the AND fold
        // is meaningful. For a capture (bit 19 clear) this lowers the AND;
        // for a distillation (bit 19 set) the AND is unchanged; only
        // rebuildAll raises it.
        let delta = ContainerFingerprint(adjective: adjective,
                                         operational: operational,
                                         provenance: provenance,
                                         operationalAnd: operational)
        try await orInto(wing: wing, room: room, delta, now: now)
        try await orInto(wing: wing, room: Self.wingRollupRoom, delta, now: now)
    }

    private func orInto(wing: String, room: String,
                        _ delta: ContainerFingerprint, now: Date) async throws {
        try await updateRow(wing: wing, room: room, now: now) { ($0 ?? .zero).merging(delta) }
    }

    /// AND an operational bitmap into the `operationalAND` column for the
    /// room and wing rows, leaving the three OR columns unchanged.
    ///
    /// Use this after a bit-CLEAR event on a LIVE (non-tombstoned) drawer
    /// to prevent the distillation sweep from falsely skipping the container.
    /// Lowering the AND is always safe (under-approximation → safe direction).
    ///
    /// Tombstone/expunge paths do NOT need to call this — the sweep only
    /// visits active drawers, so a tombstoned drawer's cleared bit 19 never
    /// causes the sweep to miss work.
    public func andInOperational(wing: String, room: String,
                                 operational: Int64,
                                 now: Date) async throws {
        try await andIntoOperational(wing: wing, room: room, operational: operational, now: now)
        try await andIntoOperational(wing: wing, room: Self.wingRollupRoom,
                                     operational: operational, now: now)
    }

    private func andIntoOperational(wing: String, room: String,
                                    operational: Int64, now: Date) async throws {
        try await updateRow(wing: wing, room: room, now: now) { current in
            // No row: nothing to lower.
            guard var fp = current else { return nil }
            fp.operationalAnd &= operational
            return fp
        }
    }
}
