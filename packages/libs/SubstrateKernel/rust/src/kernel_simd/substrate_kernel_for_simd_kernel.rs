// `SubstrateKernel` for `SimdKernel`. Kept whole because it is one impl block
// (S-535): every trait method of the SIMD backend.

use super::*;
use super::build_float_plane_layout::build_float_plane_layout;
use super::packed_family::PackedFamily;
use super::project_with_layout::project_with_layout;
use super::simhash_block_simd::simhash_block_simd;

impl SubstrateKernel for SimdKernel {
    fn kind(&self) -> crate::kernel::KernelKind { crate::kernel::KernelKind::Simd }

    // ----- popcount64 (same semantics as the scalar reference)

    fn popcount64(&self, x: u64) -> u32 {
        x.count_ones()
    }

    // ----- Hamming distance via u64x4 XOR + lane-wise popcount

    /// Hamming distance between two 256-bit fingerprints: one `u64x4`
    /// XOR, then the four lane popcounts summed. Returns the same value
    /// as `ScalarKernel` for every input.
    fn hamming_distance_256(&self, a: &Fingerprint256, b: &Fingerprint256) -> u32 {
        Self::hd256(a, b)
    }

    /// Batched Hamming distance: one probe against N candidates.
    /// Overrides the trait default, which calls `hamming_distance_256`
    /// once per candidate. This override builds the probe lanes once,
    /// outside the loop, and computes each distance inline.
    fn hamming_distance_batch(&self,
                              probe: &Fingerprint256,
                              candidates: &[Fingerprint256],
                              out: &mut [u32]) {
        debug_assert_eq!(candidates.len(), out.len(),
                         "hamming_distance_batch: candidates and out must be the same length");
        let pv = u64x4::from_array([probe.block0, probe.block1,
                                    probe.block2, probe.block3]);
        for (i, cand) in candidates.iter().enumerate() {
            let cv = u64x4::from_array([cand.block0, cand.block1,
                                        cand.block2, cand.block3]);
            let x = (pv ^ cv).to_array();
            out[i] = x[0].count_ones() + x[1].count_ones()
                   + x[2].count_ones() + x[3].count_ones();
        }
    }

    /// Top-K Hamming nearest neighbours via a sorted ladder maintained
    /// during the scan (cookbook §11.2).
    ///
    /// Keeps a K-element ladder of (distance, index) pairs sorted by
    /// distance. That avoids both the N-element scored allocation and a
    /// full sort. Distance work is O(N). Each ladder update shifts up to
    /// K entries, so the worst case is O(N · K). For candidates in random
    /// order the expected number of updates is about K · (1 + ln(N / K)),
    /// counting the first K fills, and the `d >= worst` early exit skips
    /// the ladder for candidates that cannot enter it.
    ///
    /// Tie-break (matches the scalar reference in kernel/substrate_kernel_for_scalar_kernel.rs): for equal
    /// distances the candidate with the smaller index wins. The scan runs
    /// in ascending index order. A new candidate is inserted after existing
    /// entries of equal distance, and a candidate whose distance equals the
    /// current worst is skipped, so an earlier candidate is never displaced
    /// by a later one at the same distance. `simd_hamming_top_k_ties_break_by_index_ascending`
    /// checks this top-K against `ScalarKernel`.
    ///
    /// Budget: cookbook §17.1 sets under 100 µs for K=10 over 1M rows.
    /// §17.5 gives a bandwidth floor of about 500 to 533 µs for a 32 MB
    /// scan at about 60 GB/s, so the budget depends on reducing the bytes
    /// read. The §17.1 measurement note records the figures.
    fn hamming_top_k(&self, probe: &Fingerprint256,
                     candidates: &[Fingerprint256],
                     k: usize) -> Vec<(usize, u32)> {
        if k == 0 || candidates.is_empty() { return Vec::new(); }
        let n = candidates.len();
        let effective_k = k.min(n);

        let pv = u64x4::from_array([probe.block0, probe.block1,
                                    probe.block2, probe.block3]);

        // Maintained ladder: parallel arrays of distance + index,
        // sorted ascending by distance. Sentinels (u32::MAX distance)
        // make the first K candidates always insert. Distances sit in
        // their own array because the insertion scan reads only
        // distances.
        let mut top_dist: Vec<u32> = vec![u32::MAX; effective_k];
        let mut top_idx: Vec<usize> = vec![usize::MAX; effective_k];

        // Local cached worst-in-ladder for fast early exit. Read
        // path is hot; written only when the ladder updates.
        let mut worst: u32 = u32::MAX;

        for idx in 0..n {
            let cand = &candidates[idx];
            let cv = u64x4::from_array([cand.block0, cand.block1,
                                        cand.block2, cand.block3]);
            let x = (pv ^ cv).to_array();
            let d = x[0].count_ones() + x[1].count_ones()
                  + x[2].count_ones() + x[3].count_ones();

            // Early exit: a candidate at or above the current worst
            // cannot enter the ladder. Equal distance to the worst is
            // skipped, which keeps the earlier candidate. Ties below the
            // worst are inserted after the existing equal entries (see the
            // insertion point below).
            if d >= worst { continue; }

            // Insertion point: the first slot whose distance is
            // strictly greater than d, so an equal distance stays
            // ahead of the new candidate. The scan starts at the tail,
            // which is valid because d < worst: the last slot is the
            // one displaced.
            let mut pos = effective_k - 1;
            while pos > 0 && top_dist[pos - 1] > d {
                pos -= 1;
            }

            // Shift entries [pos, K-2] one position right to
            // make room. The last entry (was at K-1) is
            // displaced and forgotten.
            let mut i = effective_k - 1;
            while i > pos {
                top_dist[i] = top_dist[i - 1];
                top_idx[i]  = top_idx[i - 1];
                i -= 1;
            }
            top_dist[pos] = d;
            top_idx[pos]  = idx;

            worst = top_dist[effective_k - 1];
        }

        // Output: drop unfilled sentinel entries. Defensive;
        // with the current logic this cannot happen because
        // effective_k <= n and the first K candidates always
        // insert.
        let mut out: Vec<(usize, u32)> = Vec::with_capacity(effective_k);
        for i in 0..effective_k {
            if top_dist[i] == u32::MAX { break; }
            out.push((top_idx[i], top_dist[i]));
        }
        out
    }

    // ----- simhash_block (delegates to the scalar reference)

    fn simhash_block(&self, input: &[u64], family: &HyperplaneFamily) -> u64 {
        substrate_types::simhash::block(input, family)
    }

    // ----- simhash_block_batch via vertical SIMD over hyperplanes

    /// Batched SimHash block: one family applied to N input
    /// vectors. The family is read-only for the whole call. Its 64
    /// planes are packed into lane layout once per batch and reused
    /// for every input. Per input, the inner loop runs 16 groups of 4
    /// hyperplanes: a u64x4 AND per input word, then lane-wise
    /// `count_ones` added into per-lane u32 counters held in plain
    /// arrays.
    fn simhash_block_batch(&self,
                           inputs: &[&[u64]],
                           family: &HyperplaneFamily,
                           out: &mut [u64]) {
        debug_assert_eq!(inputs.len(), out.len(),
                         "simhash_block_batch: inputs and out must be the same length");
        let packed = PackedFamily::new(family);
        for (i, input) in inputs.iter().enumerate() {
            out[i] = simhash_block_simd(input, &packed);
        }
    }

    // ----- float_simhash_project_batch via vertical SIMD over hyperplanes

    /// Batched float SimHash projection. Below `FLOAT_SIMHASH_BATCH_CROSSOVER`
    /// vectors, every vector takes the scalar single-vector path. From that
    /// count up, the ±1 plane layout is built once for the batch and each
    /// non-empty vector is projected by `project_with_layout`. Output is
    /// bit-identical to `ScalarKernel`. An empty vector yields
    /// `Fingerprint256::ZERO`. The preconditions and their panic messages are
    /// those of `float_simhash_project`.
    fn float_simhash_project_batch(&self,
                                   vectors: &[&[f32]],
                                   planes: &FloatSimHashPlanes,
                                   out: &mut [Fingerprint256]) {
        assert_eq!(vectors.len(), out.len(),
                   "float_simhash_project_batch: vectors and out must be the same length");
        if vectors.len() < FLOAT_SIMHASH_BATCH_CROSSOVER {
            for (i, vector) in vectors.iter().enumerate() {
                out[i] = self.float_simhash_project(vector, planes);
            }
            return;
        }
        // The layout is built at the first non-empty vector, after that
        // vector's dimension check. This keeps the checks in the order the
        // single-vector path makes them.
        let mut layout: Option<Vec<f32x4>> = None;
        for (i, vector) in vectors.iter().enumerate() {
            if vector.is_empty() {
                out[i] = Fingerprint256::ZERO;
                continue;
            }
            assert_eq!(planes.dim, vector.len(),
                       "FloatSimHashPlanes::dim ({}) must equal vector.len() ({})",
                       planes.dim, vector.len());
            let lanes = layout.get_or_insert_with(|| build_float_plane_layout(planes));
            out[i] = project_with_layout(vector, lanes);
        }
    }

    // ----- OR-reduce via u64x4 |=

    /// OR-reduce a cohort of fingerprints via `u64x4`. The accumulator
    /// is one `u64x4` value, updated by a lane-wise OR per fingerprint.
    ///
    /// For an empty cohort, returns `Fingerprint256::ZERO`
    /// (the OR identity), matching `ScalarKernel` semantics.
    fn or_reduce_256(&self, fingerprints: &[Fingerprint256]) -> Fingerprint256 {
        let mut acc = u64x4::splat(0);
        for fp in fingerprints {
            acc |= u64x4::from_array([fp.block0, fp.block1, fp.block2, fp.block3]);
        }
        let arr = acc.to_array();
        Fingerprint256 {
            block0: arr[0],
            block1: arr[1],
            block2: arr[2],
            block3: arr[3],
        }
    }

    // ----- Count-fold via a bit-sliced carry-save vertical counter
    //
    // `planes[b]` holds bit b of every column's running count, one bit
    // per column, packed into u64x4 lanes. Each fingerprint is a
    // 0-or-1-per-column vector added with a ripple-carry: sum bit is
    // `plane ^ carry`, carry out is `plane & carry`. A plane is pushed
    // when the carry runs past the last existing plane. The add loop
    // stops once no lane carries, so one add touches at most about
    // log2(n) + 1 planes. Byte-identical to the scalar reference, gated
    // by the count-fold test in kernel_simd/tests.rs under the simd-nightly feature.
    fn count_fold_256(&self, fingerprints: &[Fingerprint256]) -> CountVector256 {
        if fingerprints.is_empty() {
            return CountVector256::zero();
        }
        let zero = u64x4::splat(0);
        let mut planes: Vec<u64x4> = Vec::new();
        for fp in fingerprints {
            let mut carry = u64x4::from_array([fp.block0, fp.block1, fp.block2, fp.block3]);
            let mut b = 0usize;
            while carry != zero {
                if b == planes.len() {
                    planes.push(carry);
                    break;
                }
                let plane = planes[b];
                planes[b] = plane ^ carry;   // sum bit at this weight
                carry = plane & carry;       // carry to the next weight
                b += 1;
            }
        }
        let mut counts = [0u32; 256];
        for (b, plane) in planes.iter().enumerate() {
            let weight = 1u32 << b;
            let arr = plane.to_array();
            for lane in 0..4 {
                let mut word = arr[lane];
                let base = lane * 64;
                while word != 0 {
                    let bit = word.trailing_zeros() as usize;
                    counts[base + bit] = counts[base + bit].wrapping_add(weight);
                    word &= word - 1;
                }
            }
        }
        CountVector256::from_parts(counts, fingerprints.len() as u32)
    }

    /// Batched OR-reduce. Each cohort produces one reduced
    /// fingerprint. Order-preserving: `out[i]` is the reduction
    /// of `batches[i]`.
    ///
    /// Overrides the trait default, which calls `or_reduce_256` once
    /// per cohort. This override runs the accumulation loop inline for
    /// each cohort instead.
    fn or_reduce_batch(&self,
                       batches: &[&[Fingerprint256]],
                       out: &mut [Fingerprint256]) {
        debug_assert_eq!(batches.len(), out.len(),
                         "or_reduce_batch: batches and out must be the same length");
        for (i, batch) in batches.iter().enumerate() {
            let mut acc = u64x4::splat(0);
            for fp in batch.iter() {
                acc |= u64x4::from_array([fp.block0, fp.block1, fp.block2, fp.block3]);
            }
            let arr = acc.to_array();
            out[i] = Fingerprint256 {
                block0: arr[0],
                block1: arr[1],
                block2: arr[2],
                block3: arr[3],
            };
        }
    }
}
