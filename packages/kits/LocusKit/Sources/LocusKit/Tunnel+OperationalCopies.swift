import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - Tunnel operational copies

// Copies of a tunnel with one `operationalBitmap` field rewritten. The bit
// layout and the flag constants are in TunnelOperational.swift.
public extension Tunnel {

    /// Return a copy of this tunnel with the retired bit set (`isRetired = true`).
    ///
    /// Used internally by `DrawerStore.retireTunnel` to produce the updated
    /// tunnel value before persisting. The caller is responsible for the
    /// actual `rowStore.update` write.
    func withRetired() -> Tunnel {
        Tunnel(
            id: id,
            sourceWing: sourceWing, sourceRoom: sourceRoom, sourceDrawerId: sourceDrawerId,
            targetWing: targetWing, targetRoom: targetRoom, targetDrawerId: targetDrawerId,
            label: label, kind: kind,
            adjectiveBitmap: adjectiveBitmap,
            operationalBitmap: operationalBitmap | Tunnel.isRetiredBit,
            provenanceBitmap: provenanceBitmap,
            addedBy: addedBy, filedAt: filedAt,
            tombstonedAt: tombstonedAt, removedByBatch: removedByBatch, orderKey: orderKey,
            ext: ext
        )
    }

    /// Return a copy of this tunnel with lifecycle bits 3–5 rewritten to
    /// `lifecycle`. Used internally by `DrawerStore.respondToTunnel` to move
    /// a `.proposed` tunnel to `.active` (accepted) or `.withdrawn`
    /// (rejected). The caller is responsible for the actual `rowStore.update`
    /// write.
    func withLifecycle(_ lifecycle: TunnelLifecycle) -> Tunnel {
        Tunnel(
            id: id,
            sourceWing: sourceWing, sourceRoom: sourceRoom, sourceDrawerId: sourceDrawerId,
            targetWing: targetWing, targetRoom: targetRoom, targetDrawerId: targetDrawerId,
            label: label, kind: kind,
            adjectiveBitmap: adjectiveBitmap,
            operationalBitmap: BitField.writeField(
                Int64(lifecycle.rawValue),
                into: operationalBitmap, shift: 3, width: 3
            ),
            provenanceBitmap: provenanceBitmap,
            addedBy: addedBy, filedAt: filedAt,
            tombstonedAt: tombstonedAt, removedByBatch: removedByBatch, orderKey: orderKey,
            ext: ext
        )
    }

    /// Return a copy of this tunnel with the endorsed bit (14) set.
    ///
    /// Used by the GLK endorsement verb to produce the updated tunnel value
    /// before persisting via `DrawerStore.stampTunnelReview`. Lifecycle bits
    /// are NOT touched: an endorsed tunnel stays `.proposed` — acceptance is
    /// the user's alone.
    func withEndorsed() -> Tunnel {
        Tunnel(
            id: id,
            sourceWing: sourceWing, sourceRoom: sourceRoom, sourceDrawerId: sourceDrawerId,
            targetWing: targetWing, targetRoom: targetRoom, targetDrawerId: targetDrawerId,
            label: label, kind: kind,
            adjectiveBitmap: adjectiveBitmap,
            operationalBitmap: operationalBitmap | Tunnel.isEndorsedBit,
            provenanceBitmap: provenanceBitmap,
            addedBy: addedBy, filedAt: filedAt,
            tombstonedAt: tombstonedAt, removedByBatch: removedByBatch, orderKey: orderKey,
            ext: ext
        )
    }

    /// Return a copy of this tunnel with the contested bit (15) set.
    ///
    /// Used by the GLK review verbs when the ext ledger holds both a model
    /// endorsement and a model objection. The endorsed bit is left as-is —
    /// a contested tunnel IS endorsed by someone; contested marks the
    /// disagreement, it does not erase the endorsement.
    func withContested() -> Tunnel {
        Tunnel(
            id: id,
            sourceWing: sourceWing, sourceRoom: sourceRoom, sourceDrawerId: sourceDrawerId,
            targetWing: targetWing, targetRoom: targetRoom, targetDrawerId: targetDrawerId,
            label: label, kind: kind,
            adjectiveBitmap: adjectiveBitmap,
            operationalBitmap: operationalBitmap | Tunnel.isContestedBit,
            provenanceBitmap: provenanceBitmap,
            addedBy: addedBy, filedAt: filedAt,
            tombstonedAt: tombstonedAt, removedByBatch: removedByBatch, orderKey: orderKey,
            ext: ext
        )
    }

    /// Return a copy of this tunnel with the retired bit cleared (`isRetired = false`).
    ///
    /// Used by `DrawerStore.unretireTunnel` and `unretireTunnelAudited` to
    /// reverse retirement. Lifecycle and tombstone stay unchanged, so clearing
    /// retirement alone does not guarantee inclusion in active reads.
    func withUnretired() -> Tunnel {
        Tunnel(
            id: id,
            sourceWing: sourceWing, sourceRoom: sourceRoom, sourceDrawerId: sourceDrawerId,
            targetWing: targetWing, targetRoom: targetRoom, targetDrawerId: targetDrawerId,
            label: label, kind: kind,
            adjectiveBitmap: adjectiveBitmap,
            operationalBitmap: operationalBitmap & ~Tunnel.isRetiredBit,
            provenanceBitmap: provenanceBitmap,
            addedBy: addedBy, filedAt: filedAt,
            tombstonedAt: tombstonedAt, removedByBatch: removedByBatch, orderKey: orderKey,
            ext: ext
        )
    }
}
