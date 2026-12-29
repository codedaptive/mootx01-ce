import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

// The per-drawer derivation over these families, and the block layout they
// hash, are in DrawerFingerprint.swift.

/// The four hyperplane families for one estate, derived from its UUID.
/// Built once and held; generation is a one-time per-estate cost.
///
/// The families come from the canonical `HyperplaneFamily.blockFamilies`
/// routine, the same one the shared pairing families use, so the local
/// and shared constructions cannot drift: per-block diversified seeds
/// and the canonical widths [192, 64, 64, 64]. Only the base seed
/// differs, the estate UUID here versus the pairing nonce there.
public struct EstateFingerprintFamilies: Sendable {

    public let families: [HyperplaneFamily]
    public let estateUUID: String

    public init(estateUUID: String) {
        self.estateUUID = estateUUID
        self.families = HyperplaneFamily.blockFamilies(
            baseSeed: EstateFingerprintFamilies.baseSeed(estateUUID: estateUUID))
    }

    /// Derive the 32-byte base seed from the estate UUID. The same UUID
    /// always gives the same base, and `blockFamilies` diversifies it
    /// per block, so two replicas of an estate agree and the four
    /// families stay independent.
    static func baseSeed(estateUUID: String) -> [UInt8] {
        HyperplaneFamily.expandSeed64(FNV.hash64("GLfp-base:" + estateUUID))
    }

    /// The estate-UUID hash byte that block 3 carries (cookbook 3.5).
    var estateUUIDByte: UInt8 { UInt8(truncatingIfNeeded: FNV.hash64(estateUUID)) }
}
