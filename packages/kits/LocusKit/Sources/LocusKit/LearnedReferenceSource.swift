import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - LearnedReferenceSource

/// Where the reference was acquired from. Per cookbook § 2.4 bits 13–18,
/// contiguous. Six cases used; raws 6–63 reserved and fall back to `.user`.
/// (Distinct from the content `sourceCatalogID`, which identifies *which*
/// catalog entry; this axis records the *acquisition channel*.)
public enum LearnedReferenceSource: Int, Sendable, Codable {
    case user = 0
    case federation = 1
    case householdPairing = 2
    case fleetPairing = 3
    case tierInheritance = 4
    case pairedEstate = 5
}
