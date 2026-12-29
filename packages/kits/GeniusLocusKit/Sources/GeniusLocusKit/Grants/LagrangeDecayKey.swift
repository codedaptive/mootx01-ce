import Foundation
import SubstrateKernel

// MARK: - Clean-room provenance (load-bearing legal text — do not edit)
//
// Custody mode 3 is implemented clean-room from the algorithmic
// description in Darwish and Zarras, "Digital Forgetting Using Key
// Decay," ACM SAC 2023, DOI: 10.1145/3555776.3577641, licensed CC BY
// 4.0. No code from the authors' Python prototype is used or
// referenced. The implementation derives from the published algorithmic
// description only. The activating party's
// `experimentalIPClearanceConfirmed: true` assertion is recorded in the
// grant audit record and is their legal responsibility, not the
// substrate's. See federation disclosure controls
// Appendix B.3 and B.8.

/// Clean-room Lagrange-over-GF(p) reconstruction of a custody-mode-3
/// scope key. See the clean-room provenance note at the top of this file.
enum LagrangeDecayKey {

    /// Lagrange interpolation evaluated at x = 0 over GF(p): the constant
    /// term of the unique degree-(n−1) polynomial through `points`.
    ///
    /// L(0) = Σᵢ yᵢ · Πⱼ≠ᵢ (−xⱼ) / (xᵢ − xⱼ). Each basis denominator is
    /// inverted in GF(p) (Fermat), so the result is exact with no rounding.
    static func interpolateConstantTerm(points: [DecaySharePoint]) -> DecayFieldElement {
        var accumulator = DecayFieldElement.zero
        for i in 0..<points.count {
            var numerator = DecayFieldElement.one
            var denominator = DecayFieldElement.one
            for j in 0..<points.count where j != i {
                numerator = numerator.multiplying(points[j].x.negated())
                denominator = denominator.multiplying(points[i].x.subtracting(points[j].x))
            }
            let basis = numerator.multiplying(denominator.inverse())
            accumulator = accumulator.adding(points[i].y.multiplying(basis))
        }
        return accumulator
    }

    /// Hash the reconstructed field element (SHA-256) to a 32-byte scope key.
    ///
    /// The field element is never used as key material directly; hashing gives
    /// a uniform 256-bit key that feeds `RowCrypto` (AES-GCM-256) unchanged.
    /// Uses SubstrateKernel.SHA256 (FIPS 180-4).
    static func key(fromSecret secret: DecayFieldElement) -> [UInt8] {
        SHA256.hash([UInt8](secret.bigEndianBytes()))
    }

    /// Reconstruct the scope key from a share provider at `now`.
    ///
    /// If fewer than `threshold` shares remain valid the key has decayed
    /// past recovery: throws `GrantError.keyDecayed` (Appendix B.7 — no
    /// partial recovery is attempted). Otherwise interpolates the secret
    /// from the first `threshold` still-valid shares and hashes it to the
    /// scope key (32 bytes, AES-256 width).
    static func reconstruct(
        threshold: Int,
        provider: DecayShareProvider,
        now: Date
    ) throws -> [UInt8] {
        let valid = provider.validShareCount(now: now)
        guard valid >= threshold else { throw GrantError.keyDecayed }
        // Drift consumes shares from the tail, so the first `valid` points
        // are the recoverable ones; any K of them reconstruct the secret.
        let chosen = Array(provider.sharePoints().prefix(threshold))
        let secret = interpolateConstantTerm(points: chosen)
        return key(fromSecret: secret)
    }
}
