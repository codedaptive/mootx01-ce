// DrawerStore+AddTunnel.swift
//
// `addTunnel`: insert one tunnel, stamped, with the one-parent-per-child check.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Insert a tunnel, stamped and checked by `stampedTunnel` (LOCUSKIT_SPEC
    /// § FACT_SOURCE_REGRADE, Receiver, The local tunnel writers): the caller's `adjectiveBitmap` must be
    /// one a row may hold, bits 6-11 store the highest of the caller's tier and
    /// the endpoint drawers' tiers (an off-tier endpoint read up), and the
    /// result is checked again, so a public tunnel to a secret drawer is
    /// refused. A refusal throws `LocusKitError.invalidContent` naming the
    /// field, never the value, before any write: the inbound seam refuses the
    /// same bitmaps from a peer (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver,
    /// Refusals, Tunnels). Conflicting ids surface as duplicateKey. Returns the
    /// tunnel as stored, stamp included.
    ///
    /// Telemetry: emits `locuskit.tunnel.add_count` when monitoring is
    /// enabled. Off by default; the emit call short-circuits after a
    /// single Atomic<Bool> load when disabled.
    @discardableResult
    public func addTunnel(_ t: Tunnel) async throws -> Tunnel {
        try Self.validateNonEmpty(t.sourceWing, label: "sourceWing")
        try Self.validateNonEmpty(t.sourceRoom, label: "sourceRoom")
        try Self.validateNonEmpty(t.targetWing, label: "targetWing")
        try Self.validateNonEmpty(t.targetRoom, label: "targetRoom")
        try Self.validateNonEmpty(t.label, label: "label")
        try Self.validateNonEmpty(t.addedBy, label: "addedBy")
        let stamped = try await Self.stampedTunnel(t, rows: storage.rowStore)

        // One parent per child: a drawer may have at
        // most one non-tombstoned .parent tunnel. Kit-level constraint
        // (not a DB-level partial unique index, which PersistenceKit's
        // schema declaration does not expose).
        if t.kind == .parent, let childId = t.sourceDrawerId {
            let existing = try await storage.rowStore.query(
                table: "tunnels",
                where: .and([
                    .eq(Column(table: "tunnels", name: "kind_id"),
                         .int(Int64(TunnelKind.parent.rawValue))),
                    .idEq(Column(table: "tunnels", name: "sourceDrawerId"), childId),
                    .isNull(Column(table: "tunnels", name: "tombstonedAt"))
                ]),
                orderBy: [],
                limit: nil, offset: nil
            )
            if existing.contains(where: { LocusID.key(Self.string($0["sourceDrawerId"])).utf8.elementsEqual(LocusID.key(childId).utf8) }) {
                throw LocusKitError.invalidContent(
                    "Drawer \(childId) already has a parent tunnel")
            }
        }

        _ = try await storage.rowStore.insert(
            table: "tunnels", values: Self.tunnelValues(stamped))
        // Emit tunnel-add metric using the inserted noun's filedAt (S-92).
        // Tunnel count tracks link density growth in the estate graph.
        emitTunnelAdd(
            now: stamped.filedAt.timeIntervalSince1970,
            estateTag: estateUuid.uuidString
        )
        return stamped
    }
}
