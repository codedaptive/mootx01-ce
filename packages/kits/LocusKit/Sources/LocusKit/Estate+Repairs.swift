import EngramLib
import Foundation
import IntellectusLib
import PersistenceKit
import SubstrateML
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

public extension Estate {
    // -------------------------------------------------------------------------
    // §D.6 #4 sensitivity repair prologue helpers
    //
    // Called by ConsolidationCycle's repair prologue to restamp under-tiered
    // vague drawers and their _consolidated_from tunnels. These are correction
    // writes; "consolidation-repair" is the changedBy actor so they appear in
    // audit as a distinct repair operation rather than a user-driven mutation.
    // -------------------------------------------------------------------------

    /// Repair prologue helper (§D.6 #4): promotes a vague drawer's adjective
    /// bitmap to `newAdjective`. Records a "consolidation-repair" audit entry.
    ///
    /// Adjective sensitivity lives at bits 6–11 (shift 6, width 6) per
    /// cookbook §2.3. The caller uses BitField.writeField to compute the
    /// promoted value before calling this method.
    func repairVagueAdjectiveBitmap(drawerId: String, newAdjective: Int64, now: Date) async throws {
        try await store.mutateAdjective(
            drawerId: drawerId,
            newAdjective: newAdjective,
            changedBy: "consolidation-repair",
            reason: "sensitivity repair prologue §D.6 #4 — promoting under-tiered vague drawer",
            now: now
        )
    }

    /// Repair prologue helper (§D.6 #4): promotes a vague drawer's provenance
    /// bitmap to `newProvenance`. Records a "consolidation-repair" audit entry.
    ///
    /// Provenance sensitivity lives at bits 30–35 (shift 30, width 6) per
    /// cookbook §2.5. The caller uses BitField.writeField to compute the
    /// promoted value before calling this method.
    func repairVagueProvenance(drawerId: String, newProvenance: Int64, now: Date) async throws {
        try await store.mutateProvenance(
            drawerId: drawerId,
            newProvenance: newProvenance,
            changedBy: "consolidation-repair",
            reason: "sensitivity repair prologue §D.6 #4 — promoting under-tiered vague drawer",
            now: now
        )
    }

    /// Repair prologue helper (§D.6 #4): restamps the adjective bitmap on a
    /// tunnel through DrawerStore.updateTunnelAdjBitmap, which never drops the
    /// tier below the endpoint drawers' tiers or the tunnel's stored tier and
    /// refuses an unfileable or I-22 result before any write. No audit event.
    func updateTunnelAdjBitmap(id tunnelId: String, adjBitmap: Int64) async throws {
        try await store.updateTunnelAdjBitmap(id: tunnelId, adjBitmap: adjBitmap)
    }
}
