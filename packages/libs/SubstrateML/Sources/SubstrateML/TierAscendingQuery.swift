// TierAscendingQuery.swift
//
// Tier-ascending query protocol per cookbook § 12.4 and paper § 9.3.
//
// Federation queries traverse from a single estate to its peers to
// the aggregate tier and back. The protocol is unidirectional in
// the query direction: queries ascend, results descend, peers do
// not transit between themselves without explicit pairing (non-
// transitivity, paper § 9.6).
//
// Query parameters:
//   originating estate UUID
//   primitive name (a CognitionKit primitive)
//   primitive input (serialized parameters)
//   target tier (peer | fleet_aggregate | industry_aggregate)
//   privacy budget (epsilon, delta)
//
// Five-step protocol per cookbook § 12.4:
//   1. Local: compute the exact local result (computeLocal).
//   2. Sign with the shared key (caller responsibility).
//   3. Forward to peers or aggregator (caller responsibility).
//   4. Peer-side: apply DP noise to a contribution (applyDPToContribution).
//   5. Originator: merge local + noised peer results (combine).
// PrivacyLedger tracks per-peer budget consumption outside these steps.
//
// Used by:
//   § 12.4 cookbook  Protocol definition (this file)
//   § 9.3 paper      Protocol recapitulation
//   § 12.6 cookbook  DP OR-reduction at aggregation
//   § 12.7 cookbook  Anonymization discipline (sensitivity ceiling). The per-peer PrivacyLedger has no cookbook section.

import Foundation
import SubstrateTypes

public struct TierAscendingQuery: Sendable {
    public let originatingEstate: UUID
    public let primitiveName: String
    public let primitiveInput: Data         // canonical-encoded primitive params
    public let targetTier: TargetTier
    public let privacyBudget: DPParameters
    public let queryHLC: HLC

    public init(originatingEstate: UUID, primitiveName: String,
                primitiveInput: Data, targetTier: TargetTier,
                privacyBudget: DPParameters, queryHLC: HLC) {
        self.originatingEstate = originatingEstate
        self.primitiveName = primitiveName
        self.primitiveInput = primitiveInput
        self.targetTier = targetTier
        self.privacyBudget = privacyBudget
        self.queryHLC = queryHLC
    }
}
