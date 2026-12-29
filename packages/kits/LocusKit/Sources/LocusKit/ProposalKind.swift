import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - ProposalKind

/// What kind of write this proposal proposes. Per cookbook §2.4 bits
/// 0–5. Contiguous encoding: 9 used (raws 0…8), the rest reserved
/// within the 6-bit field.
///
/// Raws 0–5 are `.newTunnel` through `.miningPatternAdjustment`.
/// `.actionProposal` (raw 6, case 2 actuators), `.recordObservation`
/// (raw 7) and `.tierAdvisory` (raw 8, case 3 tiering) follow them.
///
/// Distinct from `GeniusLocusKit`'s Brain-layer `ProposalKind` (the
/// routing-queue signal labels) — this is the substrate row's kind
/// axis from cookbook §2.4, a different vocabulary at a different
/// altitude.
public enum ProposalKind: Int, Sendable, Codable {
    case newTunnel = 0
    case mutateDrawer = 1
    case withdrawDrawer = 2
    case newKGFact = 3
    case associationPromotion = 4
    case miningPatternAdjustment = 5
    case actionProposal = 6
    case recordObservation = 7
    case tierAdvisory = 8
}
