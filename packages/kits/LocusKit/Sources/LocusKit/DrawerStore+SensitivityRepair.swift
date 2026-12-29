// DrawerStore+SensitivityRepair.swift
//
// Tunnel adjective-bitmap repair accessor used by the consolidation sweep
// repair prologue (§D.6 #4).
//
// Sensitivity tier for tunnels lives at adjective bits 6–11 (shift 6,
// width 6) per cookbook §2.3. The consolidation sweep repair prologue
// computes the promoted bitmap value and calls this method to overwrite
// the tunnel row directly. No audit event is recorded — the drawer-level
// audit events (via repairVagueAdjectiveBitmap / repairVagueProvenance)
// are the canonical change records for the repair pass.

import Foundation
import PersistenceKit
import SubstrateKernel

extension DrawerStore {

    /// Restamp adjectiveBitmap on a tunnel (bits 6–11 carry the sensitivity
    /// tier per cookbook §2.3). Used by the consolidation repair
    /// prologue (§D.6 #4) to restamp `_consolidated_from` tunnels that lack
    /// inherited sensitivity. No audit event: this is a correction write only.
    ///
    /// Returns silently when tunnelId does not exist; a missing tunnel is not
    /// an error during a batch repair pass (the tunnel may have been expunged
    /// after consolidation ran).
    ///
    /// The new bitmap goes through `stampedTunnel` as every tunnel write does
    /// (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver, The local tunnel
    /// writers): `adjBitmap` must be one a
    /// row may hold (a tier sensitivity, a declared trust raw 0-6, never secret
    /// with public exportability), anything else throws
    /// `LocusKitError.invalidContent` naming the field, never the value, before
    /// any write; and bits 6-11 store the highest of the repair's tier, the
    /// tunnel's stored tier (read up) and the endpoint drawers' tiers, so a
    /// repair never lowers a tunnel's tier. A bitmap the floor makes secret
    /// with public (I-22) is refused the same way.
    public func updateTunnelAdjBitmap(id tunnelId: String, adjBitmap: Int64) async throws {
        if let detail = FactSourceRegrade.unfileableAccess(adjBitmap) {
            throw LocusKitError.invalidContent(detail)
        }
        // The stored tunnel names the endpoints the stamp reads.
        guard let stored = try await getTunnel(id: tunnelId) else { return }
        // The stored tier is a floor too: the derived tier never replaces it.
        let storedTier = Int64(AdjectiveSensitivity.upward(
            raw: BitField.extractField(stored.adjectiveBitmap, shift: 6, width: 6)).rawValue)
        let floored = BitField.writeField(
            max(storedTier, BitField.extractField(adjBitmap, shift: 6, width: 6)),
            into: adjBitmap, shift: 6, width: 6)
        let stamped = try await Self.stampedTunnel(
            Self.tunnel(stored, adjectiveBitmap: floored), rows: storage.rowStore)
        _ = try await storage.rowStore.update(
            table: "tunnels",
            values: ["adjectiveBitmap": .bitmap(stamped.adjectiveBitmap)],
            where: .eq(Column(table: "tunnels", name: "id"), .text(tunnelId))
        )
    }
}
