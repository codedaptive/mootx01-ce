// DrawerStore+TunnelConstruction.swift
//
// `stampedTunnel`, the stamp-and-check every tunnel writer uses, and the `tunnel` copy it returns.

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
    /// The one tunnel stamp-and-check every tunnel writer uses (LOCUSKIT_SPEC §
    /// FACT_SOURCE_REGRADE, Receiver, The local tunnel writers): `addTunnel`, the supersession cascade
    /// (`addDrawerWithCascade`, reached from `captureInTransaction` by both
    /// single and batch capture), the atomic conflict proposal,
    /// consolidation, both fold-ins, and the restamp `updateTunnelAdjBitmap`.
    ///
    /// 1. The caller's `adjectiveBitmap` must be one a row may hold
    ///    (`FactSourceRegrade.unfileableAccess`): a tier
    ///    sensitivity, a declared trust raw 0-6, never secret with public. So
    ///    the caller's tier is always one of the four.
    /// 2. Each named endpoint drawer is read through `rows` (the shared store,
    ///    or an open transaction's own rows, so a writer inside a transaction
    ///    sees its own earlier writes) and its bits 6-11 are decoded UP
    ///    (`AdjectiveSensitivity.upward(raw:)`): an off-tier endpoint is never
    ///    read as normal. A named drawer that is not held adds nothing.
    /// 3. Bits 6-11 store the highest of the caller's tier and the endpoint
    ///    tiers (the sensitivity ceiling): the derived tier is a floor, never a
    ///    replacement, so a secret tunnel to an elevated drawer stays secret.
    ///    Every other bit is the caller's. A room-level tunnel (no endpoint
    ///    drawer) keeps the caller's bitmap.
    /// 4. The stamped bitmap is checked again, so a public tunnel to a secret
    ///    drawer is refused (I-22).
    ///
    /// A refusal throws `LocusKitError.invalidContent` naming the field, never
    /// the value, and the caller writes nothing. Returns the tunnel to store.
    /// Static, so a transaction body can call it.
    static func stampedTunnel(_ t: Tunnel, rows: any RowStore) async throws -> Tunnel {
        if let detail = FactSourceRegrade.unfileableAccess(t.adjectiveBitmap) {
            throw LocusKitError.invalidContent(detail)
        }
        var tier = BitField.extractField(t.adjectiveBitmap, shift: 6, width: 6)
        for endpoint in [t.sourceDrawerId, t.targetDrawerId].compactMap({ $0 }) {
            if let row = try await LocusID.preferredRow(table: "drawers", id: endpoint,
                rows: rows, columns: ["adjectiveBitmap"]) {
                let raw = BitField.extractField(Self.int64(row["adjectiveBitmap"]), shift: 6, width: 6)
                tier = max(tier, Int64(AdjectiveSensitivity.upward(raw: raw).rawValue))
            }
        }
        let stampedBitmap = BitField.writeField(tier, into: t.adjectiveBitmap, shift: 6, width: 6)
        if let detail = FactSourceRegrade.unfileableAccess(stampedBitmap) {
            throw LocusKitError.invalidContent(detail)
        }
        return Self.tunnel(t, adjectiveBitmap: stampedBitmap)
    }

    /// `t` with `adjectiveBitmap` in place of its own; every other field kept.
    static func tunnel(_ t: Tunnel, adjectiveBitmap: Int64) -> Tunnel {
        Tunnel(
            id: t.id,
            sourceWing: t.sourceWing, sourceRoom: t.sourceRoom,
            sourceDrawerId: t.sourceDrawerId,
            targetWing: t.targetWing, targetRoom: t.targetRoom,
            targetDrawerId: t.targetDrawerId,
            label: t.label, kind: t.kind,
            adjectiveBitmap: adjectiveBitmap,
            operationalBitmap: t.operationalBitmap,
            provenanceBitmap: t.provenanceBitmap,
            addedBy: t.addedBy, filedAt: t.filedAt,
            tombstonedAt: t.tombstonedAt,
            removedByBatch: t.removedByBatch,
            orderKey: t.orderKey,
            ext: t.ext
        )
    }
}
