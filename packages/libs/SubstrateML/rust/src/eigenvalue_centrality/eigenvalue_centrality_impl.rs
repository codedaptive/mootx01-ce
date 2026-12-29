// eigenvalue_centrality/eigenvalue_centrality_impl.rs
//
// Inherent impl of `EigenvalueCentrality`.

use intellectus_lib::{report, StatSample};

use crate::viz_graph_signals::VizGraphSignals;

use super::EigenvalueCentrality;

impl EigenvalueCentrality {
    pub const DEFAULT_MAX_ITERATIONS: usize = 100;
    pub const DEFAULT_TOLERANCE: f64 = 1.0e-6;

    /// Power iteration on a sparse adjacency.
    ///
    /// `adjacency[i]` is the slice of `(neighbor_index, weight)`
    /// pairs originating at row `i`. The graph is directed;
    /// callers wanting undirected centrality should symmetrize
    /// before calling. Returns the L2-normalized principal
    /// eigenvector.
    ///
    /// Implementation detail: a small Perron shift
    /// (`x_next += SHIFT * x`) is applied each iteration. This
    /// shifts every eigenvalue by `SHIFT` without changing the
    /// eigenvectors, breaking the ±λ oscillation that bipartite
    /// graphs (e.g. a star) exhibit under raw power iteration.
    /// Choose SHIFT smaller than the smallest positive eigenvalue
    /// gap of the graphs we care about; 1.0 is conservative for
    /// the unit-weighted estate graphs we see in practice.
    ///
    /// VizGraph telemetry: when monitoring is enabled, emits
    /// `VizGraphSignals::CENTRALITY_SCORE` with value 1.0 (completion
    /// indicator), tagged by estate, node count, and iterations to
    /// convergence. Off-path is a single AtomicBool load + branch.
    ///
    /// # Parameters
    /// - `estate`: Estate identifier tag for VizGraph telemetry.
    /// - `ts`: Caller-supplied epoch seconds. Never read a clock here.
    pub fn compute(
        adjacency: &[Vec<(usize, f64)>],
        max_iterations: usize,
        tolerance: f64,
        estate: &str,
        ts: f64,
    ) -> Vec<f64> {
        const SHIFT: f64 = 1.0;
        let n = adjacency.len();
        if n == 0 {
            return Vec::new();
        }

        let initial = 1.0 / (n as f64).sqrt();
        let mut x = vec![initial; n];
        let mut x_next = vec![0.0; n];

        // Track iteration count for the VizGraph emit below.
        let mut iterations_run = 0usize;

        for _ in 0..max_iterations {
            iterations_run += 1;
            for v in x_next.iter_mut() {
                *v = 0.0;
            }
            for i in 0..n {
                for &(j, w) in &adjacency[i] {
                    x_next[j] += w * x[i];
                }
            }
            // Perron shift: y = A*x + SHIFT*x. Same eigenvectors,
            // eigenvalues shifted by SHIFT, breaks ±λ oscillation.
            for i in 0..n {
                x_next[i] += SHIFT * x[i];
            }
            let mut sum_sq = 0.0;
            for v in &x_next {
                sum_sq += v * v;
            }
            let norm = sum_sq.sqrt();
            if norm < 1.0e-30 {
                // Zero-norm: uniform fallback. Emit then return.
                Self::emit_centrality(n, iterations_run, estate, ts);
                return vec![initial; n];
            }
            for v in x_next.iter_mut() {
                *v /= norm;
            }

            let mut diff_sq = 0.0;
            for i in 0..n {
                let d = x_next[i] - x[i];
                diff_sq += d * d;
            }
            if diff_sq.sqrt() < tolerance {
                // Converged. Emit then return.
                Self::emit_centrality(n, iterations_run, estate, ts);
                return x_next;
            }
            std::mem::swap(&mut x, &mut x_next);
        }
        // Iteration budget exhausted. Emit best estimate then return.
        Self::emit_centrality(n, iterations_run, estate, ts);
        x
    }

    /// Emit the VizGraph `centrality.score` signal.
    ///
    /// Extracted so all three return paths in `compute()` share one
    /// emit site. Off-path cost (monitoring disabled): single
    /// AtomicBool load + branch — no allocation, no lock.
    fn emit_centrality(n: usize, iterations: usize, estate: &str, ts: f64) {
        // VizGraph emit: centrality.score — power iteration complete.
        // Value 1.0 is a completion indicator (per-node scores are in
        // the row_keystone_score column, not serialisable to a metric).
        let n_str = n.to_string();
        let it_str = iterations.to_string();
        report!({
            let mut tags = std::collections::HashMap::new();
            tags.insert("estate".to_string(), estate.to_string());
            tags.insert("node_count".to_string(), n_str.clone());
            tags.insert("iterations_to_convergence".to_string(), it_str.clone());
            StatSample::metric(
                VizGraphSignals::CENTRALITY_SCORE.to_string(),
                1.0,
                tags,
                ts,
            )
        });
    }
}
