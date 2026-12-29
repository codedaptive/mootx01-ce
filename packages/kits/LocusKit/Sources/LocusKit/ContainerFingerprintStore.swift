// ContainerFingerprintStore.swift
//
// Per-container bitmap aggregates for two independent pruning mechanisms
// (spec § 11.5).
//
// OR aggregate (adjectiveOR, operationalOR, provenanceOR): the bitwise OR
// of every active drawer's three bitmap fields. Recall filter ordering
// (§ 7.9.4 step 1) tests these before any per-row scan: a container
// whose OR lacks a required bit holds no matching row and is pruned.
// Soundness: a bit left set after the only row carrying it was withdrawn
// is a harmless over-approximation — extra set bits forgo a prune but
// never prune a container that holds a match. The estate ORs each
// capture in; bit-clearing mutations need no synchronous fix; rebuildAll
// at open tightens the over-approximation.
//
// AND aggregate (operationalAND): the bitwise AND of every active
// drawer's operationalBitmap. This is an under-approximation (lower
// bound): a false-absent bit is safe (room scanned unnecessarily), but
// a false-present bit is UNSAFE (room skipped with eligible work). The
// AND is initialized to -1 (AND-identity) so an empty container does
// not falsely satisfy any AND-check. An AND-check reads the aggregate to
// skip rooms whose every drawer carries a bit (bit 19 is one such
// consumer, and nothing writes it). rebuildAll at estate open recomputes
// the AND from scratch to raise stale under-approximations.
// Capture ORs lower the AND (always safe). Per-row set-events cannot raise
// the AND by the invariant — only rebuildAll can raise it. Bit-clear
// events on live drawers call andInOperational immediately.
//
// Concurrent writers (LOCUSKIT_SPEC B-7b): more than one writer updates these
// rows at once (tasks reentering this actor at its awaits, another store on
// the same storage, another process on the same SQLite file or PostgreSQL
// schema). Each OR-in and AND-in of one row is therefore one storage
// transaction (`updateRow`), never a read and a later separate write: a lost
// OR leaves a bit unset that a drawer carries (a container wrongly pruned), a
// lost AND leaves a bit set that a drawer lacks (a room wrongly skipped). The
// rebuilds replace whole rows on purpose and are not covered by this rule.

import Foundation
import PersistenceKit
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

public actor ContainerFingerprintStore {

    /// The room-key for a wing-level roll-up row, matching the
    /// node_bundles convention.
    public static let wingRollupRoom = ""

    let storage: any Storage

    public init(storage: any Storage) async throws {
        self.storage = storage
        try await LocusKitSchema.openCurrent(storage)
    }

    // MARK: - Read

    /// The OR fingerprint for a container, or nil if it has none yet.
    /// A nil result means the caller must scan: an absent aggregate is
    /// not an empty one, and pruning against it would be unsound.
    public func get(wing: String, room: String) async throws -> ContainerFingerprint? {
        let rows = try await storage.rowStore.query(
            table: "container_fingerprints",
            where: .and([
                .eq(Column(table: "container_fingerprints", name: "wing"), .text(wing)),
                .eq(Column(table: "container_fingerprints", name: "room"), .text(room))
            ]),
            orderBy: [], limit: 1, offset: nil)
        guard let row = rows.first else { return nil }
        return Self.fingerprintFromRow(row)
    }

    /// Every room-level container (room non-empty) with its OR
    /// fingerprint. Recall enumerates these to decide which containers
    /// to scan. The maintenance contract, backfill on open plus an
    /// OR-in per capture, keeps this set covering every active
    /// container, so enumerating it never misses a container that holds
    /// a match.
    public func roomLevelEntries() async throws
        -> [(wing: String, room: String, fingerprint: ContainerFingerprint)] {
        let rows = try await storage.rowStore.query(
            table: "container_fingerprints",
            where: .not(.eq(Column(table: "container_fingerprints", name: "room"),
                            .text(Self.wingRollupRoom))),
            orderBy: [OrderClause(column: Column(table: "container_fingerprints", name: "wing"),
                                  direction: .ascending)],
            limit: nil, offset: nil)
        return rows.map { (wing: Self.stringValueOf($0["wing"]),
                           room: Self.stringValueOf($0["room"]),
                           fingerprint: Self.fingerprintFromRow($0)) }
    }

}
