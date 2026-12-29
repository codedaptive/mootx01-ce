// GeniusLocusKit+topologyChangeSignature.swift
//
// The governor's composite topology-change watermark: eleven row counts that
// move on writes the audit-only probe (AuditProbe.swift) does not see.

import Foundation
import LocusKit
import PersistenceKit

extension GeniusLocusKit {

    /// Returns a composite topology-change signature for `handle` as eleven
    /// comma-delimited counts:
    /// `"audit,tunnels,kgFacts,retired,endorsed,contested,proposed,superseded,withdrawn,nodes,tombstonedNodes"`.
    ///
    /// Each component covers a write path the others miss:
    ///
    ///   - `audit`: drawer captures write an audit event.
    ///   - `tunnels`, `kgFacts`: standalone tunnel and KG-fact writes
    ///     (`DrawerStore.addTunnel`, `DrawerStore.addKGFact`) insert a bare
    ///     row with no audit event.
    ///   - `retired`, `endorsed`, `contested`: tunnels with that
    ///     `operationalBitmap` flag set. Retiring a tunnel and the review
    ///     ladder's endorse and object verbs rewrite an existing row, so the
    ///     row counts alone do not move.
    ///   - `proposed`, `superseded`, `withdrawn`: tunnels in that lifecycle
    ///     (bits 3-5). An objection to an unendorsed proposal withdraws it
    ///     without setting any flag.
    ///   - `nodes`: every node row (root, wings, rooms, chests).
    ///     `NodeStore.createNode` and `createChest` insert a row with no
    ///     audit event.
    ///   - `tombstonedNodes`: node rows with `lifecycle == 1`.
    ///     `NodeStore.tombstoneNode` and `createChest`'s revival of a
    ///     tombstoned chest rewrite `lifecycle` in place, so `nodes` does not
    ///     move.
    ///
    /// Every tunnel and node component counts tombstoned rows too. Two
    /// signatures are equal iff all eleven counts are equal. Paired opposite
    /// edits (one tunnel retired while another is restored, or one node
    /// tombstoned while a chest is revived) leave every count unchanged and
    /// the signature equal. Other in-place node rewrites, such as
    /// `NodeStore.updateMerkleRoot`, are not counted. A saved value in any
    /// other format (the nine-count one included) never compares equal, so
    /// the governor recomputes once.
    ///
    /// When `handle` is not open, returns `"0,0,0,0,0,0,0,0,0,0,0"`. An open
    /// estate always holds its root node, so no open estate signs as that.
    /// On the next due duty, a different saved signature bypasses the
    /// governor's watermark skip; subsequent estate reads can still fail.
    ///
    /// Called by `graphCentralityScan` and `topologySnapshotDuty`. NOT called by
    /// `preferenceScan` — preferences model recall-trace reward history, which
    /// is driven by drawer captures (audited); tunnel and KG-fact writes do not
    /// affect recall traces, so the audit-only watermark is correct and sufficient
    /// for that duty.
    ///
    /// - Complexity: eleven independent `SELECT COUNT(*)` calls.
    public func topologyChangeSignature(for handle: EstateHandle) async throws -> String {
        guard registry[handle] != nil, let storage = storages[handle] else {
            return "0,0,0,0,0,0,0,0,0,0,0"
        }
        try requireMountedForRead(handle)
        let bitmap = Column(table: "tunnels", name: "operationalBitmap")
        let lifecycleMask: Int64 = 0b111 << 3
        let tunnelFilters: [StoragePredicate] = [
            .bitmaskAll(bitmap, mask: Tunnel.isRetiredBit),
            .bitmaskAll(bitmap, mask: Tunnel.isEndorsedBit),
            .bitmaskAll(bitmap, mask: Tunnel.isContestedBit),
        ] + [TunnelLifecycle.proposed, .superseded, .withdrawn].map {
            .bitwiseEq(bitmap, expected: Int64($0.rawValue) << 3, mask: lifecycleMask)
        }
        var counts = [
            try await storage.auditLog.count(),
            try await storage.rowStore.count(table: "tunnels", where: nil),
            try await storage.rowStore.count(table: "kg_facts", where: nil),
        ]
        for filter in tunnelFilters {
            counts.append(try await storage.rowStore.count(table: "tunnels", where: filter))
        }
        counts.append(try await storage.rowStore.count(table: "nodes", where: nil))
        counts.append(try await storage.rowStore.count(
            table: "nodes", where: .eq(Column(table: "nodes", name: "lifecycle"), .int(1))))
        return counts.map(String.init).joined(separator: ",")
    }
}
