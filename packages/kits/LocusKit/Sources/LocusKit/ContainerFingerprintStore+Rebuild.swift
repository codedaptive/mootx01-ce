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
    // MARK: - Rebuild (tightening after bit-clearing mutations)

    /// Recompute a room's OR and AND from its active drawers and replace
    /// the stored row. Use after withdrawals or expunges, or to backfill.
    ///
    /// For each drawer, the operationalBitmap is used both in the OR fold
    /// (via `merging`) and in the AND fold (via `operationalAnd:` param).
    /// The AND starts at -1 (identity) and is narrowed to the true AND
    /// of all drawers — this is the only path that can raise an AND bit.
    @discardableResult
    public func rebuildRoom(wing: String, room: String,
                            activeDrawers: [Drawer],
                            now: Date) async throws -> ContainerFingerprint {
        var acc = ContainerFingerprint.zero
        for d in activeDrawers {
            acc = acc.merging(ContainerFingerprint(adjective: d.adjectiveBitmap,
                                                   operational: d.operationalBitmap,
                                                   provenance: d.provenance,
                                                   operationalAnd: d.operationalBitmap))
        }
        try await put(wing: wing, room: room, acc, now: now)
        return acc
    }

    /// Recompute a wing-level row as the OR/AND of its room-level rows.
    /// The room rows already carry the correct `operationalAND`; this
    /// folds them into the wing rollup via `merging` (which ANDs them).
    @discardableResult
    public func rollUpWing(wing: String, now: Date) async throws -> ContainerFingerprint {
        let rows = try await storage.rowStore.query(
            table: "container_fingerprints",
            where: .and([
                .eq(Column(table: "container_fingerprints", name: "wing"), .text(wing)),
                .not(.eq(Column(table: "container_fingerprints", name: "room"),
                         .text(Self.wingRollupRoom)))
            ]),
            orderBy: [], limit: nil, offset: nil)
        var acc = ContainerFingerprint.zero
        for row in rows { acc = acc.merging(Self.fingerprintFromRow(row)) }
        try await put(wing: wing, room: Self.wingRollupRoom, acc, now: now)
        return acc
    }

    /// Rebuild every container from the full active drawer set, so both
    /// the OR and AND aggregates cover all active rows. Called on open
    /// to make an existing estate's aggregates complete and accurate.
    /// This is the ONLY path that can raise an AND bit (correct a stale
    /// under-approximation left by a session's captures).
    ///
    /// `now` is required: it is the updatedAt stamp written to every row
    /// it rebuilds. `Estate.open` passes the manifest's lastModified, so
    /// no rebuild reads the wall clock.
    public func rebuildAll(
        activeDrawers: [Drawer],
        nodeNames: [String: (wing: String, room: String)],
        now: Date
    ) async throws {
        var byContainer: [String: [String: [Drawer]]] = [:]
        for d in activeDrawers {
            let names = nodeNames[d.parentNodeId] ?? (wing: "", room: "")
            byContainer[names.wing, default: [:]][names.room, default: []].append(d)
        }
        for (wing, rooms) in byContainer {
            for (room, drawers) in rooms {
                try await rebuildRoom(wing: wing, room: room, activeDrawers: drawers, now: now)
            }
        }
        // The wing roll-ups come from ONE read of every room row, grouped by
        // wing, instead of `rollUpWing`'s own query once per wing: that
        // query scans the table each time, so open cost is wings × rows on
        // a many-wing estate.
        let roomRows = try await storage.rowStore.query(
            table: "container_fingerprints",
            where: .not(.eq(Column(table: "container_fingerprints", name: "room"), .text(Self.wingRollupRoom))),
            orderBy: [], limit: nil, offset: nil)
        var wingAcc: [String: ContainerFingerprint] = [:]
        for row in roomRows {
            guard case .text(let wing)? = row["wing"] else { continue }
            wingAcc[wing] = (wingAcc[wing] ?? .zero).merging(Self.fingerprintFromRow(row))
        }
        for wing in byContainer.keys {
            try await put(wing: wing, room: Self.wingRollupRoom, wingAcc[wing] ?? .zero, now: now)
        }
    }
}
