// Substrate+Propose.swift
//
// `Substrate.propose` (cookbook § 10.7).

import Foundation
import SubstrateTypes

extension Substrate {
    // ============================================================
    // § 10.7 — propose
    // ============================================================

    @discardableResult
    public mutating func propose(
        adjectiveBitmap: Int64,
        operationalBitmap: Int64,
        provenanceBitmap: Int64,
        latticeAnchor: LatticeAnchor,
        fingerprint: Fingerprint256,
        actor: String = "mcp_agent",
        ts: Double = 0.0
    ) -> Result<UUID, SubstrateError> {
        // Forward ts to capture so the telemetry stamp is the caller's wall time.
        return capture(nounType: .proposal,
                        adjectiveBitmap: adjectiveBitmap,
                        operationalBitmap: operationalBitmap,
                        provenanceBitmap: provenanceBitmap,
                        latticeAnchor: latticeAnchor,
                        fingerprint: fingerprint,
                        actor: actor,
                        ts: ts)
    }
}
