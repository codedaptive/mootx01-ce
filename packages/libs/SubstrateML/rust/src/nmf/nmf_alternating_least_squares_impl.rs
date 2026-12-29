// nmf/nmf_alternating_least_squares_impl.rs
//
// Inherent impl of `NMFAlternatingLeastSquares`: the factorization.

use intellectus_lib::{report, StatSample};

use crate::random_walks::SplitMix64;
use crate::viz_graph_signals::VizGraphSignals;

use super::{NMFAlternatingLeastSquares, NMFFactorization};

impl NMFAlternatingLeastSquares {
    /// VizGraph telemetry: when monitoring is enabled, emits
    /// `VizGraphSignals::NMF_FACTOR` with the final reconstruction error,
    /// tagged by estate, matrix dimensions, and rank.
    /// Off-path is a single AtomicBool load + branch — no allocation.
    ///
    /// # Parameters
    /// - `estate`: Estate identifier tag for VizGraph telemetry.
    /// - `ts`: Caller-supplied epoch seconds. Never read a clock here.
    pub fn factorize(v: &[Vec<f32>],
                     rank: usize,
                     max_iterations: usize,
                     tolerance: f32,
                     seed: u64,
                     estate: &str,
                     ts: f64) -> NMFFactorization {
        assert!(!v.is_empty(), "V must have at least one row");
        let m = v.len();
        let n = v[0].len();
        assert!(n > 0, "V must have at least one column");
        assert!(rank > 0 && rank <= m.min(n), "rank out of range");

        // Domain preconditions: rectangular, finite, non-negative.
        for (i, row) in v.iter().enumerate() {
            assert!(row.len() == n,
                "V is not rectangular: row 0 has {} columns but row {} has {}",
                n, i, row.len());
            for (j, &val) in row.iter().enumerate() {
                assert!(val.is_finite(),
                    "V[{}][{}] is not finite ({})", i, j, val);
                assert!(val >= 0.0,
                    "V[{}][{}] is negative ({}): NMF requires V >= 0", i, j, val);
            }
        }

        let mut rng = SplitMix64::new(seed);
        let mut w: Vec<Vec<f32>> = (0..m).map(|_|
            (0..rank).map(|_| (rng.next() & 0xFFFF) as f32 / 0xFFFF as f32).collect()
        ).collect();
        let mut h: Vec<Vec<f32>> = (0..rank).map(|_|
            (0..n).map(|_| (rng.next() & 0xFFFF) as f32 / 0xFFFF as f32).collect()
        ).collect();

        let mut prev_error = f32::INFINITY;
        let mut iterations = 0;
        let eps: f32 = 1e-9;

        for it in 0..max_iterations {
            iterations = it + 1;

            // H update: H *= (Wᵀ V) / (Wᵀ W H + eps)
            let wt_v = Self::mat_mul_atb(&w, v);
            let wt_w = Self::mat_mul_atb(&w, &w);
            let wt_wh = Self::mat_mul(&wt_w, &h);
            for k in 0..rank {
                for j in 0..n {
                    let num = wt_v[k][j];
                    let den = wt_wh[k][j] + eps;
                    let mut new_v = h[k][j] * num / den;
                    if new_v < 0.0 { new_v = 0.0; }
                    h[k][j] = new_v;
                }
            }

            // W update: W *= (V Hᵀ) / (W H Hᵀ + eps)
            let v_ht = Self::mat_mul_abt(v, &h);
            let h_ht = Self::mat_mul_abt(&h, &h);
            let w_hht = Self::mat_mul(&w, &h_ht);
            for i in 0..m {
                for k in 0..rank {
                    let num = v_ht[i][k];
                    let den = w_hht[i][k] + eps;
                    let mut new_v = w[i][k] * num / den;
                    if new_v < 0.0 { new_v = 0.0; }
                    w[i][k] = new_v;
                }
            }

            let err = Self::reconstruction_error(v, &w, &h);
            if (prev_error - err).abs() < tolerance { break; }
            prev_error = err;
        }

        let final_error = Self::reconstruction_error(v, &w, &h);
        let result = NMFFactorization { w, h, rank, iterations, final_error };

        // VizGraph emit: nmf.factor — factorisation complete.
        // Value = final reconstruction error (how well V ≈ W × H).
        // The Topology theme-overlay layer uses W and H to assign
        // latent-theme colours to nodes; this signal fires once the
        // matrices are ready for that rendering pass.
        //
        // Off-path when monitoring is disabled: single AtomicBool load
        // + branch. Closure is NEVER evaluated when monitoring is off.
        let m_str = m.to_string();
        let n_str = n.to_string();
        let rank_str = rank.to_string();
        let final_err_val = result.final_error as f64;
        report!({
            let mut tags = std::collections::HashMap::new();
            tags.insert("estate".to_string(), estate.to_string());
            tags.insert("rows".to_string(), m_str.clone());
            tags.insert("cols".to_string(), n_str.clone());
            tags.insert("rank".to_string(), rank_str.clone());
            StatSample::metric(
                VizGraphSignals::NMF_FACTOR.to_string(),
                final_err_val,
                tags,
                ts,
            )
        });

        result
    }
}
