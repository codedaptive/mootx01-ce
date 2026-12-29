use super::Hyperplane;

impl Hyperplane {
    /// Build a hyperplane from its two masks. Panics if the masks differ
    /// in length or cannot cover `bit_length` bits.
    pub fn new(positive_mask: Vec<u64>, negative_mask: Vec<u64>,
               bit_length: usize) -> Self {
        assert_eq!(positive_mask.len(), negative_mask.len(),
                   "masks must have equal length");
        assert!(positive_mask.len() * 64 >= bit_length,
                "mask length must cover bit_length");
        Self { positive_mask, negative_mask, bit_length }
    }

    /// Computes `sign(<v, h>)` for binary `v`. Returns true if the dot
    /// product is strictly positive. Ties (dot product == 0, including
    /// all-zero input) resolve to false. The rule is fixed here so every
    /// port resolves ties the same way. Panics if `v` is not the mask length.
    #[inline]
    pub fn sign(&self, v: &[u64]) -> bool {
        assert_eq!(v.len(), self.positive_mask.len(),
                   "input must match hyperplane mask length");
        let mut pos: u32 = 0;
        let mut neg: u32 = 0;
        // Masks are indexed, not zipped: a short mask must panic, not truncate.
        for (i, &word) in v.iter().enumerate() {
            pos = pos.wrapping_add((word & self.positive_mask[i]).count_ones());
            neg = neg.wrapping_add((word & self.negative_mask[i]).count_ones());
        }
        pos > neg
    }
}
