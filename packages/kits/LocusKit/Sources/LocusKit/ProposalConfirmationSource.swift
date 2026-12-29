import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - ProposalConfirmationSource

/// Who or what confirms this proposal. Per cookbook §2.4 bits 12–17.
/// Contiguous encoding; 4 used (raws 0…3).
///
/// `.human` and `.agent` are interactive confirmations;
/// `.automatedThreshold` is a confidence-gated automatic accept;
/// `.actuator` (case 2) is an actuator policy confirming an action
/// proposal it executed.
public enum ProposalConfirmationSource: Int, Sendable, Codable {
    case human = 0
    case agent = 1
    case automatedThreshold = 2
    case actuator = 3
}
