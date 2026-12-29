// The `SubstrateKernel` trait. Kept whole because it is one declaration:
// its required methods and default bodies cannot be split across files.

use super::*;

pub trait SubstrateKernel: Send + Sync {
    /// Identify the concrete kernel kind. Useful for runtime
    /// introspection (stress-test reporting, dispatcher tests,
    /// logging). The default impl is overridden by every
    /// concrete kernel.
    fn kind(&self) -> KernelKind {
        KernelKind::Scalar
    }

    fn popcount64(&self, x: u64) -> u32;
    fn hamming_distance_256(&self, a: &Fingerprint256, b: &Fingerprint256) -> u32;
    fn or_reduce_256(&self, fingerprints: &[Fingerprint256]) -> Fingerprint256;
    fn hamming_top_k(&self, probe: &Fingerprint256,
                     candidates: &[Fingerprint256],
                     k: usize) -> Vec<(usize, u32)>;
    /// Single-block SimHash: 64 bits over an input vector with
    /// one hyperplane family. Callers compose four invocations
    /// (one per family) for a full Fingerprint256.
    fn simhash_block(&self, input: &[u64], family: &HyperplaneFamily) -> u64;

    // ----- Batched variants
    //
    // Default impls are loops over the pair-at-a-time ops above,
    // so trait extensions are non-breaking and every backend gets
    // correct (if slow) batched behavior for free. Performance
    // backends override these to amortize per-call overhead across
    // a SIMD dispatch unit.

    /// Hamming distance between `probe` and every candidate in
    /// `candidates`. Output is the same length as `candidates`,
    /// indexed identically.
    fn hamming_distance_batch(&self,
                              probe: &Fingerprint256,
                              candidates: &[Fingerprint256],
                              out: &mut [u32]) {
        debug_assert_eq!(candidates.len(), out.len(),
                         "hamming_distance_batch: candidates and out must be the same length");
        for (i, cand) in candidates.iter().enumerate() {
            out[i] = self.hamming_distance_256(probe, cand);
        }
    }

    /// SimHash block over each input vector in `inputs`, all
    /// against the same hyperplane family. Output is the same
    /// length as `inputs`, indexed identically.
    fn simhash_block_batch(&self,
                           inputs: &[&[u64]],
                           family: &HyperplaneFamily,
                           out: &mut [u64]) {
        debug_assert_eq!(inputs.len(), out.len(),
                         "simhash_block_batch: inputs and out must be the same length");
        for (i, input) in inputs.iter().enumerate() {
            out[i] = self.simhash_block(input, family);
        }
    }

    /// OR-reduce each batch of fingerprints independently. Output
    /// is the same length as `batches`, indexed identically.
    fn or_reduce_batch(&self,
                       batches: &[&[Fingerprint256]],
                       out: &mut [Fingerprint256]) {
        debug_assert_eq!(batches.len(), out.len(),
                         "or_reduce_batch: batches and out must be the same length");
        for (i, batch) in batches.iter().enumerate() {
            out[i] = self.or_reduce_256(batch);
        }
    }

    /// Count-fold a slice of fingerprints into a count-vector: for
    /// each of the 256 bit positions, the number of members with that
    /// bit set, plus the member count. The bundle-algebra fold; the
    /// OR-reduce above is its degenerate case (each count saturated at one).
    /// The default is the scalar reference; performance backends override
    /// with a vectorized vertical counter, gated against the reference
    /// by the conformance harness.
    fn count_fold_256(&self, fingerprints: &[Fingerprint256]) -> CountVector256 {
        CountVector256::fold(fingerprints)
    }

    /// Count-fold each batch independently. Output is the same length
    /// as `batches`, indexed identically.
    fn count_fold_batch(&self,
                        batches: &[&[Fingerprint256]],
                        out: &mut [CountVector256]) {
        debug_assert_eq!(batches.len(), out.len(),
                         "count_fold_batch: batches and out must be the same length");
        for (i, batch) in batches.iter().enumerate() {
            out[i] = self.count_fold_256(batch);
        }
    }

    /// Float-input SimHash projection: sign-quantize the dot product of
    /// `vector` against each of 256 ±1 hyperplanes carried by `planes` into a
    /// `Fingerprint256` (bit k set ⟺ ⟨vector, plane_k⟩ > 0). The float analog of
    /// `simhash_block`; the dispatch home for `SubstrateML.FloatSimHash.project`
    /// (SUBSTRATEKERNEL_SPEC § 5.4). Planes are passed in as data — generated
    /// from a seed in SubstrateML — so the kernel does pure signed-sum-and-sign
    /// with no RNG. No backend overrides this single-vector method; the
    /// SIMD override is on `float_simhash_project_batch` (SUBSTRATEKERNEL_SPEC § 5.4).
    fn float_simhash_project(
        &self,
        vector: &[f32],
        planes: &FloatSimHashPlanes,
    ) -> Fingerprint256 {
        // An empty vector has no components, so every dot product is 0.0
        // and no bit is set. Returns the zero fingerprint.
        if vector.is_empty() {
            return Fingerprint256::ZERO;
        }
        let dim = vector.len();
        // Invariant: planes must be materialised for exactly this vector
        // dimensionality. A dim mismatch means the caller used the wrong
        // plane set. The assert below rejects that before the inner loop
        // could index sign_bits out of bounds or produce nonsense bits
        // (SUBSTRATEKERNEL_SPEC § 5.4).
        assert_eq!(
            planes.dim, dim,
            "FloatSimHashPlanes::dim ({}) must equal vector.len() ({})",
            planes.dim, dim
        );
        // 256 planes of `dim` sign bits each, packed plane-major: plane k,
        // component i is bit k * dim + i. Rounded up to whole u64 words.
        let expected_words = (256 * dim + 63) / 64;
        assert!(
            planes.sign_bits.len() >= expected_words,
            "FloatSimHashPlanes::sign_bits too short: need {} words, got {}",
            expected_words,
            planes.sign_bits.len()
        );
        let mut blocks: [u64; 4] = [0, 0, 0, 0];
        for k in 0..256 {
            let mut sum: f32 = 0.0;
            let base = k * dim;
            for i in 0..dim {
                let bit_index = base + i;
                // A set sign bit is +1.0 and a clear bit is -1.0, so each plane
                // is a ±1 vector and the dot product is a signed sum.
                let is_positive = (planes.sign_bits[bit_index >> 6] >> (bit_index & 63)) & 1 == 1;
                let plane: f32 = if is_positive { 1.0 } else { -1.0 };
                sum += plane * vector[i];
            }
            // Strict >: a zero dot product leaves the bit clear.
            if sum > 0.0 {
                blocks[k / 64] |= 1u64 << (k % 64);
            }
        }
        Fingerprint256::new(blocks[0], blocks[1], blocks[2], blocks[3])
    }

    /// Float-input SimHash projection over a batch of vectors. `out` has the
    /// same length as `vectors` and is indexed identically: slot `j` holds
    /// exactly what `float_simhash_project(vectors[j], planes)` returns.
    /// Panics when the two lengths differ.
    ///
    /// The default is a loop over the single-vector method, so every backend
    /// is correct without an override. `SimdKernel` (built with `simd-nightly`)
    /// overrides it: from
    /// `FLOAT_SIMHASH_BATCH_CROSSOVER` vectors up it vectorizes across
    /// hyperplanes and builds one ±1 plane layout for the whole batch;
    /// below that count it stays per-vector (SUBSTRATEKERNEL_SPEC § 5.4).
    fn float_simhash_project_batch(
        &self,
        vectors: &[&[f32]],
        planes: &FloatSimHashPlanes,
        out: &mut [Fingerprint256],
    ) {
        assert_eq!(
            vectors.len(),
            out.len(),
            "float_simhash_project_batch: vectors and out must be the same length"
        );
        for (i, vector) in vectors.iter().enumerate() {
            out[i] = self.float_simhash_project(vector, planes);
        }
    }
}
