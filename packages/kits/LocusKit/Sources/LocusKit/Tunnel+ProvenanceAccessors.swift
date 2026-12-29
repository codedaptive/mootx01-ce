import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - Tunnel provenance accessors

// Tunnel provenanceBitmap layout (recall-driven dreaming, low-to-high):
//   bit  0   is_dreamed   (1 bit) — set by dreaming pipeline when the
//            tunnel was proposed by REM-ALPHA or REM-THETA (emergent channel).
//            Cleared for declared tunnels (palace tunnels.json, vault wikilinks,
//            user-explicit `capture` tunnel frames). OMEGA retires only tunnels
//            where is_dreamed = 1 (§ 12.8 "provenance = dreamed AND not
//            reinforced by recall"). Declared tunnels (is_dreamed = 0) are
//            NEVER retired by OMEGA regardless of recall activity.
//   bits 1–63 reserved for future provenance axes.
public extension Tunnel {

    /// Bit 0 of `provenanceBitmap` — dreamed-provenance flag.
    ///
    /// Set to 1 when this tunnel entered the substrate through the dreaming
    /// pipeline (REM-ALPHA or REM-THETA co-recall proposal, subsequently
    /// accepted). Set to 0 for all declared tunnels (palace `tunnels.json`,
    /// vault wikilinks, user-explicit `capture` frames). OMEGA's retire predicate
    /// requires `isDreamed == true` — declared tunnels are never retired (§ 12.8).
    static let isDreamedBit: Int64 = 1 << 0

    /// True when this tunnel has dreamed provenance (emerged from REM-ALPHA
    /// or REM-THETA co-recall). False for all declared tunnels.
    ///
    /// Computed from bit 0 of `provenanceBitmap` — no Bool stored property.
    var isDreamed: Bool {
        provenanceBitmap & Tunnel.isDreamedBit != 0
    }

    /// Return a copy of this tunnel with `isDreamed` stamped (bit 0 set).
    ///
    /// Used when the dreaming pipeline forms a real Tunnel from an accepted
    /// proposal. Declared tunnels never call this method — their
    /// `provenanceBitmap` leaves bit 0 at 0.
    func withDreamedProvenance() -> Tunnel {
        Tunnel(
            id: id,
            sourceWing: sourceWing, sourceRoom: sourceRoom, sourceDrawerId: sourceDrawerId,
            targetWing: targetWing, targetRoom: targetRoom, targetDrawerId: targetDrawerId,
            label: label, kind: kind,
            adjectiveBitmap: adjectiveBitmap,
            operationalBitmap: operationalBitmap,
            provenanceBitmap: provenanceBitmap | Tunnel.isDreamedBit,
            addedBy: addedBy, filedAt: filedAt,
            tombstonedAt: tombstonedAt, removedByBatch: removedByBatch, orderKey: orderKey,
            ext: ext
        )
    }
}
