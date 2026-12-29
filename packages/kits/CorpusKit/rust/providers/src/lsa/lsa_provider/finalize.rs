use corpus_kit::{RetrainingBudget, RetrainingOutcome, RetrainingSkipReason};
use substrate_kernel::float_vec_ops;
use substrate_ml::svd::JacobiSvd;

use crate::reduced_vocab::select_reduced_vocabulary;

use super::LsaProvider;

impl LsaProvider {
    // MARK: Finalization

    /// Compute TF-IDF matrix and run JacobiSvd.
    ///
    /// Must be called after all `train` calls and before `embed`/`embed_float`.
    ///
    /// ## TF-IDF formula
    ///
    ///   tf(t, d)   = ln(1 + raw_count(t, d))   [f32::ln]
    ///   idf(t)     = ln((N + 1) / (df(t) + 1))
    ///   tfidf(t,d) = tf(t, d) * idf(t)
    pub fn finalize(&mut self) {
        let _ = self.finalize_with_budget(&RetrainingBudget::unbounded());
    }

    pub fn finalize_with_budget(&mut self, budget: &RetrainingBudget) -> RetrainingOutcome {
        let n = self.counts.document_count();
        if n > budget.max_documents {
            return RetrainingOutcome::Skipped(RetrainingSkipReason::DocumentLimit { actual: n, limit: budget.max_documents });
        }
        if let Some(reason) = budget.cancellation_reason() { return RetrainingOutcome::Skipped(reason); }
        if n == 0 || self.counts.vocabulary_size() == 0 {
            return RetrainingOutcome::Completed;
        }

        // factor over a reduced, informative sub-vocabulary so the
        // dense SVD is `docs × K` (feasible) instead of `docs × full-vocab`
        // (~10^15 ops, infeasible). The reduced vocab (`reduced_vocab`) is
        // frozen here and drives query projection. `vocab_size` below is the
        // REDUCED column count — the SVD block that follows keys on it.
        let reduced = select_reduced_vocabulary(
            &self.counts.vocab,
            &self.counts.df_counts,
            n,
            self.reduced_vocab_cap,
        );
        let vocab_size = reduced.size();
        if vocab_size == 0 {
            self.vt = Vec::new();
            self.idf_weights = Vec::new();
            return RetrainingOutcome::Completed;
        }

        // IDF over REDUCED columns, using the full-corpus df, through the one
        // smoothed IDF every distributional provider shares (f32::ln — same
        // transcendental as Swift's `log()` on f32).
        self.idf_weights = vec![0.0_f32; vocab_size];
        for (&full_idx, &col) in &reduced.full_index_to_column {
            let df = *self.counts.df_counts.get(&full_idx).unwrap_or(&0);
            self.idf_weights[col] =
                crate::term_document_counts::smoothed_inverse_document_frequency(df, n);
        }

        // TF-IDF matrix M (numDocs × K, row-major). Map each doc's TF entries
        // whose term is in the reduced vocab to its reduced column; drop the rest.
        let mut m: Vec<Vec<f32>> = vec![vec![0.0_f32; vocab_size]; n];
        for (doc_idx, doc_tf) in self.counts.tf_counts.iter().enumerate() {
            for (&full_idx, &count) in doc_tf {
                if let Some(&col) = reduced.full_index_to_column.get(&full_idx) {
                    let tf = (1.0 + count as f32).ln();
                    m[doc_idx][col] = tf * self.idf_weights[col];
                }
            }
        }
        self.basis_vocab = reduced.term_to_column;

        // Effective rank: min(requested, min(numDocs, K)).
        let effective_rank = self.rank.min(n.min(vocab_size));

        // SVD on M (numDocs × vocabSize).
        // JacobiSvd requires m >= n. Tall and wide orientations are both handled here;
        // the swap is part of the cross-port contract.
        let sweeps = self.svd_sweeps.min(budget.max_sweeps);
        let svd_result = if n >= vocab_size {
            // Tall or square: SVD on M directly.
            match JacobiSvd::decompose_cancellable(&m, effective_rank, sweeps, || budget.cancellation_reason().is_some()) {
                Ok(result) => result,
                Err(_) => return RetrainingOutcome::Skipped(budget.cancellation_reason().unwrap_or(RetrainingSkipReason::Cancelled)),
            }
        } else {
            // Wide matrix: SVD on Mᵀ (vocabSize × numDocs), then swap U/Vt.
            let mut mt: Vec<Vec<f32>> = vec![vec![0.0_f32; n]; vocab_size];
            for i in 0..n {
                for j in 0..vocab_size {
                    mt[j][i] = m[i][j];
                }
            }
            let transposed = match JacobiSvd::decompose_cancellable(&mt, effective_rank, sweeps, || budget.cancellation_reason().is_some()) {
                Ok(result) => result,
                Err(_) => return RetrainingOutcome::Skipped(budget.cancellation_reason().unwrap_or(RetrainingSkipReason::Cancelled)),
            };
            let k = transposed.rank;
            // Swap: doc U = transposedSVD.Vt transposed (numDocs × k)
            let u_new: Vec<Vec<f32>> = (0..n)
                .map(|d| (0..k).map(|r| transposed.vt[r][d]).collect())
                .collect();
            // doc Vt = transposedSVD.U transposed (k × vocabSize)
            let vt_new: Vec<Vec<f32>> = (0..k)
                .map(|r| (0..vocab_size).map(|j| transposed.u[j][r]).collect())
                .collect();
            substrate_ml::svd::SvdResult {
                u: u_new,
                singular_values: transposed.singular_values,
                vt: vt_new,
                rank: k,
            }
        };

        let k = svd_result.rank;
        self.sigma = svd_result.singular_values.clone();
        self.vt = svd_result.vt.clone();
        self.effective_rank = k;
        // Retain the raw left singular vectors so serialize_basis can emit U
        // byte-identically across ports.
        self.u = svd_result.u.clone();

        // Pre-compute document embeddings: U[d] · Σ, then L2-normalise.
        self.doc_vecs = (0..n)
            .map(|d| {
                let v: Vec<f32> = (0..k)
                    .map(|r| svd_result.u[d][r] * self.sigma[r])
                    .collect();
                // l2_normalize takes Vec<f32> by value and returns Vec<f32>.
                float_vec_ops::l2_normalize(v)
            })
            .collect();
        RetrainingOutcome::Completed
    }
}
