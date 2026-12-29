// decay_field_element.rs — DecayFieldElement, a 256-bit element of GF(2^256 − 189):
// the field constants, constructors, byte conversions and field arithmetic.
// The limb-level primitives live in `decay_field_element/limb_arithmetic.rs`.

mod limb_arithmetic;

/// p = 2^256 − 189, little-endian. limb0 = 0xFF..FF − 188 = 0xFF..FF43.
const PRIME: [u64; 4] = [
    0xFFFF_FFFF_FFFF_FF43,
    0xFFFF_FFFF_FFFF_FFFF,
    0xFFFF_FFFF_FFFF_FFFF,
    0xFFFF_FFFF_FFFF_FFFF,
];

/// 2^256 ≡ REDUCTION_CONSTANT (mod p). Used in the pseudo-Mersenne fold.
const REDUCTION_CONSTANT: u64 = 189;

/// p − 2: Fermat inverse exponent (a^(p-2) = a^(-1) in GF(p)).
const PRIME_MINUS_TWO: [u64; 4] = [
    0xFFFF_FFFF_FFFF_FF41,
    0xFFFF_FFFF_FFFF_FFFF,
    0xFFFF_FFFF_FFFF_FFFF,
    0xFFFF_FFFF_FFFF_FFFF,
];

/// A 256-bit element of GF(p), stored as four little-endian u64 limbs,
/// always normalised to [0, p).
///
/// Exposed as `pub` so conformance tests can call `LagrangeDecayKey::key_from_secret`
/// and check its output against the shared vectors.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DecayFieldElement {
    limbs: [u64; 4],
}

impl DecayFieldElement {
    pub const ZERO: DecayFieldElement = DecayFieldElement { limbs: [0, 0, 0, 0] };
    pub const ONE: DecayFieldElement = DecayFieldElement { limbs: [1, 0, 0, 0] };

    /// Construct from already-normalised limbs (must be < p).
    fn new_normalised(limbs: [u64; 4]) -> Self {
        DecayFieldElement { limbs }
    }

    /// Reduce arbitrary-width little-endian limbs into [0, p).
    fn new_reducing(wide: &[u64]) -> Self {
        DecayFieldElement { limbs: Self::reduce(wide) }
    }

    /// Construct from a small unsigned integer (fits in one limb).
    pub fn from_u64(v: u64) -> Self {
        Self::new_reducing(&[v, 0, 0, 0])
    }

    /// Interpret 32 big-endian bytes as an integer, reduce mod p.
    pub fn from_big_endian(data: &[u8]) -> Self {
        assert!(data.len() <= 32);
        let mut limbs = [0u64; 4];
        for (offset, &byte) in data.iter().rev().enumerate() {
            if offset >= 32 { break; }
            let limb_index = offset / 8;
            let shift = (offset % 8) * 8;
            limbs[limb_index] |= (byte as u64) << shift;
        }
        Self::new_reducing(&limbs)
    }

    /// Emit the element as 32 big-endian bytes (fixed width, zero-padded).
    pub fn to_big_endian(&self) -> [u8; 32] {
        let mut out = [0u8; 32];
        for limb_index in 0..4 {
            let limb = self.limbs[limb_index];
            for byte_in_limb in 0..8 {
                let value = ((limb >> (byte_in_limb * 8)) & 0xFF) as u8;
                // Most-significant limb/byte goes to the front of `out`.
                let big_endian_index = 31 - (limb_index * 8 + byte_in_limb);
                out[big_endian_index] = value;
            }
        }
        out
    }

    // MARK: - Field arithmetic

    pub fn add(&self, other: &DecayFieldElement) -> DecayFieldElement {
        // Sum is < 2p; a carry out of the 256-bit add is folded via 189.
        let (sum, carry) = Self::add_limbs(&self.limbs, &other.limbs);
        let mut wide = [0u64; 5];
        wide[..4].copy_from_slice(&sum);
        wide[4] = carry;
        Self::new_reducing(&wide)
    }

    pub fn sub(&self, other: &DecayFieldElement) -> DecayFieldElement {
        if Self::ge(&self.limbs, &other.limbs) {
            let (diff, _) = Self::sub_limbs(&self.limbs, &other.limbs);
            Self::new_normalised(diff)
        } else {
            // a − b with a < b: add p first to keep the result non-negative.
            let (a_plus_p, carry) = Self::add_limbs(&self.limbs, &PRIME);
            let (diff, _) = Self::sub_limbs(&a_plus_p, &other.limbs);
            let mut wide = [0u64; 5];
            wide[..4].copy_from_slice(&diff);
            wide[4] = carry;
            Self::new_reducing(&wide)
        }
    }

    pub fn neg(&self) -> DecayFieldElement {
        DecayFieldElement::ZERO.sub(self)
    }

    pub fn mul(&self, other: &DecayFieldElement) -> DecayFieldElement {
        Self::new_reducing(&Self::mul_full(&self.limbs, &other.limbs))
    }

    /// Multiplicative inverse via Fermat's little theorem: a^(p−2) = a^(−1).
    pub fn inv(&self) -> DecayFieldElement {
        Self::pow(*self, &PRIME_MINUS_TWO)
    }
}
