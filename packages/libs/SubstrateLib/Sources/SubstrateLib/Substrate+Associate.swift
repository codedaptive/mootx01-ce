// Substrate+Associate.swift
//
// `Substrate.associate` (cookbook § 10.8).

import Foundation
import SubstrateTypes

extension Substrate {
    // ============================================================
    // § 10.8 — associate
    // ============================================================

    @discardableResult
    public mutating func associate(
        rowA: UUID, rowB: UUID,
        signalSourcesBitset: UInt16,
        weight: Float,
        adjectiveBitmap: Int64,
        operationalBitmap: Int64,
        provenanceBitmap: Int64,
        latticeAnchor: LatticeAnchor,
        fingerprint: Fingerprint256,
        actor: String = "dreaming_daemon",
        ts: Double = 0.0
    ) -> Result<UUID, SubstrateError> {
        // An association is captured as a noun-typed row, the same as any
        // other row. `rowA`, `rowB`, `signalSourcesBitset` and `weight` reach
        // nothing: they are accepted and discarded, and no lineage is set.
        // The new row carries only the bitmaps, anchor and fingerprint passed
        // here, plus the id `capture` mints. The Rust port discards the same
        // four arguments.
        _ = rowA; _ = rowB; _ = signalSourcesBitset; _ = weight
        // Forward ts to capture so the telemetry stamp is the caller's wall time.
        return capture(nounType: .association,
                        adjectiveBitmap: adjectiveBitmap,
                        operationalBitmap: operationalBitmap,
                        provenanceBitmap: provenanceBitmap,
                        latticeAnchor: latticeAnchor,
                        fingerprint: fingerprint,
                        actor: actor,
                        ts: ts)
    }
}
