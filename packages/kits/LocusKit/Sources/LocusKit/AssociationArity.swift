import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - AssociationArity

/// The arity of an association. Per cookbook §2.4 bits 18–19. Contiguous
/// encoding. Nothing in LocusKit writes these bits, so every association is
/// `.binary`; `.nAry` (raw 1) is defined, and no LocusKit path writes it.
public enum AssociationArity: Int, Sendable, Codable {
    case binary = 0
    case nAry = 1
}
