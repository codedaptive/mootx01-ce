// Substrate+Learn.swift
//
// `Substrate.learn` (cookbook § 10.9).

import Foundation
import SubstrateTypes

extension Substrate {
    // ============================================================
    // § 10.9 — learn
    // ============================================================

    @discardableResult
    public mutating func learn(
        adjectiveBitmap: Int64,
        operationalBitmap: Int64,
        provenanceBitmap: Int64,
        latticeAnchor: LatticeAnchor,
        fingerprint: Fingerprint256,
        actor: String = "learn",
        ts: Double = 0.0
    ) -> Result<UUID, SubstrateError> {
        // Forward ts to capture so the telemetry stamp is the caller's wall time.
        return capture(nounType: .learnedReference,
                        adjectiveBitmap: adjectiveBitmap,
                        operationalBitmap: operationalBitmap,
                        provenanceBitmap: provenanceBitmap,
                        latticeAnchor: latticeAnchor,
                        fingerprint: fingerprint,
                        actor: actor,
                        ts: ts)
    }
}
