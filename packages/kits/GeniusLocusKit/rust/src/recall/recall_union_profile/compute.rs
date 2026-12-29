// RecallUnionProfile: the zero profile and `compute` over the score columns.

use super::RecallUnionProfile;

impl RecallUnionProfile {
    /// Zero profile — all fields 0.0. Returned when the candidate buffer
    /// is empty.
    pub const ZERO: Self = Self {
        locus_sharpness: 0.0,
        bm25_sharpness: 0.0,
        vector_sharpness: 0.0,
        signal_agreement: 0.0,
        redundancy: 0.0,
        matrix_coherence: 0.0,
    };

    /// Compute a union profile from the populated (and already normalised) parallel
    /// score columns that make up the candidate buffer.
    ///
    /// Parameters:
    ///   - locus_col / bm25_col / vector_col: the normalised per-candidate score columns.
    ///   - co_occurrence_col: the matrix co-occurrence column (after normalization).
    ///   - source_masks: the u16 lane-membership bitset per candidate.
    ///   - final_col: the normalised final score column (for redundancy top-16 selection).
    ///   - count: number of populated slots in every column.
    ///   - primary_source_count: number of lanes that contributed ≥ 1 hit.
    #[allow(clippy::too_many_arguments)]
    pub fn compute(
        locus_col: &[f32],
        bm25_col: &[f32],
        vector_col: &[f32],
        co_occurrence_col: &[f32],
        source_masks: &[u16],
        final_col: &[f32],
        count: usize,
        primary_source_count: usize,
    ) -> Self {
        if count == 0 {
            return Self::ZERO;
        }

        let n = count;
        let divisor = primary_source_count.max(1) as f32;

        // Sharpness: population standard deviation of each score column.
        let locus_sharpness  = Self::std_dev(&locus_col[..n]);
        let bm25_sharpness   = Self::std_dev(&bm25_col[..n]);
        let vector_sharpness = Self::std_dev(&vector_col[..n]);

        // Signal agreement: mean of popcount(source_mask[i]) / primary_source_count.
        let mut agreement_sum: f32 = 0.0;
        for i in 0..n {
            agreement_sum += source_masks[i].count_ones() as f32 / divisor;
        }
        let signal_agreement = agreement_sum / n as f32;

        // Redundancy: mean pairwise sourceMask Jaccard over top-16 by final score.
        let top16_count = n.min(16);
        let mut indexed: Vec<(usize, f32)> = (0..n).map(|i| (i, final_col[i])).collect();
        indexed.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        let top_indices: Vec<usize> = indexed[..top16_count].iter().map(|(i, _)| *i).collect();

        let mut pair_sum: f32 = 0.0;
        let mut pair_count: usize = 0;
        for a in 0..top_indices.len() {
            for b in (a + 1)..top_indices.len() {
                let ia = top_indices[a];
                let ib = top_indices[b];
                let and_bits = source_masks[ia] & source_masks[ib];
                let or_bits  = source_masks[ia] | source_masks[ib];
                let jaccard: f32 = if or_bits == 0 {
                    0.0
                } else {
                    and_bits.count_ones() as f32 / or_bits.count_ones() as f32
                };
                pair_sum += jaccard;
                pair_count += 1;
            }
        }
        let redundancy: f32 = if pair_count > 0 {
            pair_sum / pair_count as f32
        } else {
            0.0
        };

        // matrixCoherence: mean co-occurrence score over top-16.
        let mut co_sum: f32 = 0.0;
        for &idx in &top_indices {
            co_sum += co_occurrence_col[idx];
        }
        let matrix_coherence: f32 = if top16_count > 0 {
            co_sum / top16_count as f32
        } else {
            0.0
        };

        Self {
            locus_sharpness,
            bm25_sharpness,
            vector_sharpness,
            signal_agreement,
            redundancy,
            matrix_coherence,
        }
    }

    /// Population standard deviation of a slice.
    fn std_dev(col: &[f32]) -> f32 {
        let n = col.len();
        if n == 0 {
            return 0.0;
        }
        let sum: f32 = col.iter().sum();
        let mean = sum / n as f32;
        let variance: f32 = col.iter().map(|&v| {
            let d = v - mean;
            d * d
        }).sum::<f32>() / n as f32;
        variance.sqrt()
    }
}
