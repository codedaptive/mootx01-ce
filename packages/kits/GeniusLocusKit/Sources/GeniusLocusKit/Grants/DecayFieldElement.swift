import Foundation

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

/// A 256-bit field element in GF(p), the prime field custody mode 3's
/// Lagrange reconstruction runs over.
///
/// ## Why a prime field, not floating point
/// Threshold reconstruction must be exact: the same K-of-N shares must
/// reconstruct the identical secret on any platform, with no rounding.
/// Lagrange interpolation needs division, which only closes over a
/// field; the integers do not. So the math runs in GF(p).
///
/// ## Why p = 2²⁵⁶ − 189
/// `p = 2^256 - 189` is the largest prime below 2²⁵⁶. It is chosen for
/// two reasons. (1) Field elements are full 256-bit values, so the
/// reconstructed secret carries up to 256 bits of entropy before it is
/// hashed to the scope key — matching the AES-256 key width with
/// no entropy bottleneck imposed by the field. (2) It is a
/// pseudo-Mersenne prime: because `2^256 ≡ 189 (mod p)`, reducing a
/// wide product is a cheap fold (multiply the high half by 189 and add
/// it back), avoiding a general division. Arithmetic is built from
/// `multipliedFullWidth` / `addingReportingOverflow` on `UInt64` limbs
/// so it carries no dependency on the `UInt128` stdlib type (which is
/// gated to newer OS versions than this package's deployment floor).
///
/// Stored as four little-endian `UInt64` limbs (`limbs[0]` least
/// significant), always normalized to the range `[0, p)`.
struct DecayFieldElement: Sendable, Equatable {

    /// Four little-endian 64-bit limbs, always `< p`.
    fileprivate let limbs: [UInt64]

    /// p = 2²⁵⁶ − 189, little-endian. limb0 = 0xFFFF…FF43 because
    /// (2²⁵⁶ − 1) − 188 = 2²⁵⁶ − 189 and 0xFF − 0xBC = 0x43.
    static let prime: [UInt64] = [
        0xFFFF_FFFF_FFFF_FF43,
        0xFFFF_FFFF_FFFF_FFFF,
        0xFFFF_FFFF_FFFF_FFFF,
        0xFFFF_FFFF_FFFF_FFFF
    ]

    /// The fold constant: 2²⁵⁶ ≡ `reductionConstant` (mod p).
    static let reductionConstant: UInt64 = 189

    /// p − 2, the Fermat inverse exponent (aᵖ⁻² = a⁻¹ in GF(p)).
    /// p − 2 = 2²⁵⁶ − 191; limb0 = 0xFF − 0xBE = 0x41.
    fileprivate static let primeMinusTwo: [UInt64] = [
        0xFFFF_FFFF_FFFF_FF41,
        0xFFFF_FFFF_FFFF_FFFF,
        0xFFFF_FFFF_FFFF_FFFF,
        0xFFFF_FFFF_FFFF_FFFF
    ]

    static let zero = DecayFieldElement(normalized: [0, 0, 0, 0])
    static let one = DecayFieldElement(normalized: [1, 0, 0, 0])

    /// Construct from already-normalized limbs (`< p`, exactly 4).
    private init(normalized limbs: [UInt64]) {
        self.limbs = limbs
    }

    /// Reduce arbitrary-width little-endian limbs into `[0, p)`.
    init(reducing wide: [UInt64]) {
        self.limbs = DecayFieldElement.reduce(wide)
    }

    init(_ value: UInt64) {
        self.init(reducing: [value, 0, 0, 0])
    }

    /// Interpret 32 big-endian bytes as an integer and reduce mod p.
    /// Used to seed the secret and polynomial coefficients from a hash.
    init(reducingBigEndian data: Data) {
        var limbs = [UInt64](repeating: 0, count: 4)
        // Big-endian bytes: the first byte is most significant. Pack into
        // little-endian limbs (limb 0 holds the least-significant 8 bytes).
        let bytes = [UInt8](data)
        for (offset, byte) in bytes.reversed().enumerated() where offset < 32 {
            let limbIndex = offset / 8
            let shift = UInt64((offset % 8) * 8)
            limbs[limbIndex] |= UInt64(byte) << shift
        }
        self.init(reducing: limbs)
    }

    /// The element as 32 big-endian bytes (fixed width, zero-padded).
    func bigEndianBytes() -> Data {
        var out = [UInt8](repeating: 0, count: 32)
        for limbIndex in 0..<4 {
            let limb = limbs[limbIndex]
            for byteInLimb in 0..<8 {
                let value = UInt8((limb >> UInt64(byteInLimb * 8)) & 0xFF)
                // Most-significant limb/byte goes to the front of `out`.
                let bigEndianIndex = 31 - (limbIndex * 8 + byteInLimb)
                out[bigEndianIndex] = value
            }
        }
        return Data(out)
    }

    // MARK: Field operations

    func adding(_ other: DecayFieldElement) -> DecayFieldElement {
        // Sum is < 2p; carry out of the 256-bit add is folded as 189.
        let (sum, carry) = DecayFieldElement.addLimbs(limbs, other.limbs)
        return DecayFieldElement(reducing: sum + [carry])
    }

    func subtracting(_ other: DecayFieldElement) -> DecayFieldElement {
        // a − b in [0, p): if a ≥ b a plain subtract suffices, otherwise
        // add p first so the result stays non-negative.
        if DecayFieldElement.greaterOrEqual(limbs, other.limbs) {
            let (diff, _) = DecayFieldElement.subLimbs(limbs, other.limbs)
            return DecayFieldElement(normalized: diff)
        }
        let (aPlusP, carry) = DecayFieldElement.addLimbs(limbs, DecayFieldElement.prime)
        let (diff, _) = DecayFieldElement.subLimbs(aPlusP, other.limbs)
        // a + p − b with a < b < p is in (0, p), so the carry limb is 0
        // after the subtraction; reduce defensively in case carry was set.
        return DecayFieldElement(reducing: diff + [carry])
    }

    func negated() -> DecayFieldElement {
        DecayFieldElement.zero.subtracting(self)
    }

    func multiplying(_ other: DecayFieldElement) -> DecayFieldElement {
        DecayFieldElement(reducing: DecayFieldElement.mulFull(limbs, other.limbs))
    }

    /// Multiplicative inverse via Fermat's little theorem: a⁻¹ = aᵖ⁻².
    /// Defined for every nonzero element of GF(p).
    func inverse() -> DecayFieldElement {
        DecayFieldElement.pow(self, DecayFieldElement.primeMinusTwo)
    }

}
