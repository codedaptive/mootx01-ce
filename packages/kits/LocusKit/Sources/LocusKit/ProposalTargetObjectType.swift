import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - ProposalTargetObjectType

/// The kind of row this proposal targets. Per cookbook §2.4 bits 6–11.
/// Contiguous encoding; 7 used (raws 0…6).
///
/// `.noneBrandNew` marks a proposal that creates a row not yet in the
/// substrate (e.g. a `.newTunnel` proposal), where `targetRowID` is
/// empty. `.systemState` (case 2) targets the estate's own state
/// rather than a noun row.
public enum ProposalTargetObjectType: Int, Sendable, Codable {
    case drawer = 0
    case tunnel = 1
    case kgfact = 2
    case association = 3
    case noneBrandNew = 4
    case ambientSample = 5
    case systemState = 6
}
