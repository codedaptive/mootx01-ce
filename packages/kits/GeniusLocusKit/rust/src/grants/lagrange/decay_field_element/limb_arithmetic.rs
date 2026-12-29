// limb_arithmetic.rs — DecayFieldElement's limb-level primitives: limb add and
// subtract, comparison, the schoolbook multiply, pseudo-Mersenne reduction and
// square-and-multiply exponentiation.

use super::{DecayFieldElement, PRIME, REDUCTION_CONSTANT};

impl DecayFieldElement {
    // MARK: - Limb-level arithmetic primitives

    /// Add two 4-limb arrays, returning the sum and the carry out.
    pub(super) fn add_limbs(a: &[u64; 4], b: &[u64; 4]) -> ([u64; 4], u64) {
        let mut result = [0u64; 4];
        let mut carry: u64 = 0;
        for i in 0..4 {
            let (s1, o1) = a[i].overflowing_add(b[i]);
            let (s2, o2) = s1.overflowing_add(carry);
            result[i] = s2;
            carry = if o1 { 1 } else { 0 } + if o2 { 1 } else { 0 };
        }
        (result, carry)
    }

    /// Subtract `b` from `a` (4-limb), returning the difference and borrow.
    pub(super) fn sub_limbs(a: &[u64; 4], b: &[u64; 4]) -> ([u64; 4], u64) {
        let mut result = [0u64; 4];
        let mut borrow: u64 = 0;
        for i in 0..4 {
            let (d1, o1) = a[i].overflowing_sub(b[i]);
            let (d2, o2) = d1.overflowing_sub(borrow);
            result[i] = d2;
            borrow = if o1 { 1 } else { 0 } + if o2 { 1 } else { 0 };
        }
        (result, borrow)
    }

    /// `a >= b` for 4-limb little-endian values.
    pub(super) fn ge(a: &[u64; 4], b: &[u64; 4]) -> bool {
        for i in (0..4).rev() {
            if a[i] != b[i] { return a[i] > b[i]; }
        }
        true // equal
    }

    /// 64×64 → (hi:u64, lo:u64) using u128, stable-Rust equivalent of the
    /// nightly `u64::widening_mul`.
    #[inline(always)]
    fn wide_mul(a: u64, b: u64) -> (u64, u64) {
        let wide = (a as u128) * (b as u128);
        ((wide >> 64) as u64, wide as u64)
    }

    /// Add two variable-length little-endian arrays.
    fn add_var(a: &[u64], b: &[u64]) -> Vec<u64> {
        let n = a.len().max(b.len());
        let mut result = vec![0u64; n + 1];
        let mut carry: u64 = 0;
        for i in 0..n {
            let av = if i < a.len() { a[i] } else { 0 };
            let bv = if i < b.len() { b[i] } else { 0 };
            let (s1, o1) = av.overflowing_add(bv);
            let (s2, o2) = s1.overflowing_add(carry);
            result[i] = s2;
            carry = if o1 { 1 } else { 0 } + if o2 { 1 } else { 0 };
        }
        result[n] = carry;
        result
    }

    /// Schoolbook 4×4-limb multiply producing an 8-limb product, via `wide_mul`.
    pub(super) fn mul_full(a: &[u64; 4], b: &[u64; 4]) -> [u64; 8] {
        let mut result = [0u64; 8];
        for i in 0..4 {
            let mut carry: u64 = 0;
            for j in 0..4 {
                let (hi, lo) = Self::wide_mul(a[i], b[j]);
                let (s1, o1) = result[i + j].overflowing_add(lo);
                let (s2, o2) = s1.overflowing_add(carry);
                result[i + j] = s2;
                carry = hi.wrapping_add(if o1 { 1 } else { 0 }).wrapping_add(if o2 { 1 } else { 0 });
            }
            result[i + 4] = result[i + 4].wrapping_add(carry);
        }
        result
    }

    /// Reduce an arbitrary-width little-endian value into [0, p) using the
    /// pseudo-Mersenne identity 2^256 ≡ 189 (mod p).
    pub(super) fn reduce(input: &[u64]) -> [u64; 4] {
        let mut value: Vec<u64> = input.to_vec();
        // Pad to at least 4 limbs.
        while value.len() < 4 { value.push(0); }

        // Fold high limbs back multiplied by 189 until only 4 remain.
        while value.len() > 4 {
            let low = value[..4].to_vec();
            let high = &value[4..];
            // Multiply high (the part representing value / 2^256) by 189.
            let mut folded: Vec<u64> = vec![0u64; high.len() + 1];
            let mut carry: u64 = 0;
            for (i, &h) in high.iter().enumerate() {
                let (hi, lo) = Self::wide_mul(h, REDUCTION_CONSTANT);
                let (s1, o1) = lo.overflowing_add(carry);
                folded[i] = s1;
                carry = hi.wrapping_add(if o1 { 1 } else { 0 });
            }
            folded[high.len()] = carry;

            value = Self::add_var(&low, &folded);
            // Remove trailing zeros while preserving at least 4 limbs.
            while value.len() > 4 && *value.last().unwrap() == 0 {
                value.pop();
            }
        }

        let mut result: [u64; 4] = value[..4].try_into().unwrap();
        // Final conditional subtractions: result < 2p → at most two subtracts.
        while Self::ge(&result, &PRIME) {
            let (diff, _) = Self::sub_limbs(&result, &PRIME);
            result = diff;
        }
        result
    }

    /// Modular exponentiation by square-and-multiply, MSB to LSB over the
    /// 256-bit exponent. Used for the Fermat inverse.
    pub(super) fn pow(base: DecayFieldElement, exponent: &[u64; 4]) -> DecayFieldElement {
        let mut result = DecayFieldElement::ONE;
        for limb_index in (0..4).rev() {
            let limb = exponent[limb_index];
            for bit in (0..64).rev() {
                result = result.mul(&result);
                if (limb >> bit) & 1 == 1 {
                    result = result.mul(&base);
                }
            }
        }
        result
    }
}
