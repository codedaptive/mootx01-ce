use super::split_mix64::SplitMix64;
use super::{Hyperplane, HyperplaneFamily};

impl HyperplaneFamily {
    /// Assemble a family. Panics if `block_index` is 4 or more, `planes`
    /// does not hold exactly 64 entries, or any plane's `bit_length`
    /// differs from `input_bit_length`.
    pub fn new(block_index: usize,
               input_bit_length: usize,
               planes: Vec<Hyperplane>) -> Self {
        assert!(block_index < 4, "block index must be 0..3");
        assert_eq!(planes.len(), 64,
                   "hyperplane family requires exactly 64 planes");
        for p in &planes {
            assert_eq!(p.bit_length, input_bit_length,
                       "all planes must share input bit length");
        }
        Self { block_index, input_bit_length, planes }
    }

    /// Deterministic generation from a 32-byte seed (`&[u8; 32]`). The
    /// caller supplies the seed; this function neither chooses nor
    /// stores it. Two calls with the same seed, input_bit_length and
    /// density produce identical planes. The families then differ only
    /// if their stored block_index differs, which does not change the
    /// planes. Distinct seeds can produce
    /// identical planes: the seed folds into one 64-bit PRNG state,
    /// and that fold is symmetric in the last three 8-byte words, so
    /// seeds that differ only by permuting those words give the same
    /// state. Estates reach this through `block_families`, which gives
    /// each block its own diversified seed (LOCUSKIT_SPEC B-7c).
    ///
    /// `block_index` is stored in the result but does not change the planes.
    ///
    /// `density` controls the proportion of non-zero entries in
    /// each plane. 1.0 means dense ±1; 0.5 means roughly half
    /// the bits are 0 (the sparse hyperplane case).
    pub fn generate(seed: &[u8; 32],
                    block_index: usize,
                    input_bit_length: usize,
                    density: f64) -> HyperplaneFamily {
        assert!(density > 0.0 && density <= 1.0,
                "density must be in (0, 1]");
        let mut rng = SplitMix64::new(seed);
        let word_count = input_bit_length.div_ceil(64);
        let mut planes = Vec::with_capacity(64);
        for _ in 0..64 {
            let mut pos = vec![0u64; word_count];
            let mut neg = vec![0u64; word_count];
            for bit in 0..input_bit_length {
                let r = rng.next();
                // Compute threshold safely. At density = 1.0,
                // (u64::MAX as f64) rounds up past u64::MAX, so
                // r < threshold would miss r == u64::MAX. Treat
                // density >= 1.0 as "every bit active" to avoid that.
                let is_active = if density >= 1.0 {
                    true
                } else {
                    let threshold = (u64::MAX as f64 * density) as u64;
                    r < threshold
                };
                if is_active {
                    let sign_draw = rng.next();
                    if sign_draw & 1 == 1 {
                        pos[bit / 64] |= 1u64 << (bit % 64);
                    } else {
                        neg[bit / 64] |= 1u64 << (bit % 64);
                    }
                }
            }
            planes.push(Hyperplane::new(pos, neg, input_bit_length));
        }
        HyperplaneFamily::new(block_index, input_bit_length, planes)
    }

    /// Stable 64-bit hash of the family's content, used for audit
    /// trails when a pairing is established or dissolved. FNV-1a
    /// over the canonical wire serialization: block_index (1 byte),
    /// input_bit_length (4 bytes BE), then for each of the 64
    /// planes the positive_mask and negative_mask words BE.
    /// Two families with identical content produce identical hashes;
    /// two with any difference produce different hashes with high
    /// probability.
    pub fn canonical_hash(&self) -> u64 {
        let mut bytes = vec![self.block_index as u8];
        bytes.extend_from_slice(&(self.input_bit_length as u32).to_be_bytes());
        for plane in &self.planes {
            for w in &plane.positive_mask {
                bytes.extend_from_slice(&w.to_be_bytes());
            }
            for w in &plane.negative_mask {
                bytes.extend_from_slice(&w.to_be_bytes());
            }
        }
        crate::fnv::hash64_bytes(&bytes)
    }

    /// Canonical per-block SimHash input widths (cookbook section 3):
    /// block 0 is the 192-bit bitmap triple, blocks 1..3 are 64-bit
    /// facet words.
    pub const CANONICAL_BLOCK_WIDTHS: [usize; 4] = [192, 64, 64, 64];

    /// Generate the canonical four-block family set from one 32-byte
    /// base seed, `base_seed`, which the caller supplies. LocusKit
    /// passes a base derived from the estate UUID; the shared pairing
    /// families pass their own. `base_seed` is not the seed given to
    /// `generate`: each block's seed is diversified from it (generate
    /// does not vary on block_index), and each block uses its
    /// canonical width.
    pub fn block_families(base_seed: &[u8; 32], density: f64) -> [HyperplaneFamily; 4] {
        [
            HyperplaneFamily::generate(&Self::diversified_seed(base_seed, 0), 0, 192, density),
            HyperplaneFamily::generate(&Self::diversified_seed(base_seed, 1), 1, 64, density),
            HyperplaneFamily::generate(&Self::diversified_seed(base_seed, 2), 2, 64, density),
            HyperplaneFamily::generate(&Self::diversified_seed(base_seed, 3), 3, 64, density),
        ]
    }

    /// Fold a base seed (any length; `block_families` passes 32 bytes) and the
    /// low byte of `block_index` into one 64-bit FNV-1a state, then expand it to
    /// 32 bytes with `expand_seed_64`, giving each block its own seed. Reducing
    /// the base to one digest limits the output to at most 64 bits of base-seed
    /// entropy. FNV-1a is not cryptographic. Output must stay byte-identical
    /// across ports.
    pub fn diversified_seed(base: &[u8], block_index: usize) -> [u8; 32] {
        let mut bytes = base.to_vec();
        bytes.push(block_index as u8);
        Self::expand_seed_64(crate::fnv::hash64_bytes(&bytes))
    }

    /// Expand a 64-bit seed to 32 bytes via four SplitMix64 rounds.
    /// Output must stay byte-identical across ports.
    pub fn expand_seed_64(seed: u64) -> [u8; 32] {
        let mut out = [0u8; 32];
        let mut state = seed;
        for i in 0..4 {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^= z >> 31;
            for j in 0..8 {
                out[i * 8 + j] = ((z >> (j * 8)) & 0xFF) as u8;
            }
        }
        out
    }
}
