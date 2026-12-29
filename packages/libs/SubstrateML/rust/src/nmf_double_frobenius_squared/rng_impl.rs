// nmf_double_frobenius_squared/rng_impl.rs
//
// Inherent impl of `Rng`.

use super::rng::Rng;

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }

    pub(super) fn next_unit_nonneg(&mut self) -> f64 {
        let bits = self.next_u64() >> 11;              // top 53 bits
        let raw = bits as f64 / (1u64 << 53) as f64;
        raw.max(1e-3)
    }
}
