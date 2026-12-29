// svd/jacobi_svd_impl.rs
//
// Inherent impl of `JacobiSvd`: `decompose`, `decompose_cancellable` and the
// per-round fan-out (`process_round`, `rotate_pair`). Its `unsafe` is the
// per-round raw-pointer fan-out, whose aliasing safety is the schedule's
// column-disjointness (see the svd.rs header). This file is over 150 lines
// because that fan-out and `decompose_cancellable`, which drives it, stay in one
// file so the aliasing-safety argument reads in one place.

use super::{JacobiSvd, JacobiSvdCancelled, SvdResult};

impl JacobiSvd {
    /// Decompose A into U, Σ, Vᵀ via one-sided cyclic Jacobi SVD.
    ///
    /// # Parameters
    /// - `a`: Input matrix, m × n (row-major nested vec), m ≥ n.
    /// - `rank`: Number of singular triplets to return. Clamped to min(m, n).
    /// - `sweeps`: Number of full cyclic sweeps. Default 30. MUST match
    ///   every other call site when bit-identity is required.
    ///
    /// # Panics
    /// Panics if A is empty, non-rectangular, m < n, or rank < 1.
    pub fn decompose(a: &[Vec<f32>], rank: usize, sweeps: usize) -> SvdResult {
        Self::decompose_cancellable(a, rank, sweeps, || false)
            .expect("constant cancellation predicate cannot cancel")
    }

    /// Decompose with cancellation before allocation and between tournament rounds.
    pub fn decompose_cancellable(
        a: &[Vec<f32>], rank: usize, sweeps: usize,
        mut should_cancel: impl FnMut() -> bool,
    ) -> Result<SvdResult, JacobiSvdCancelled> {
        if should_cancel() { return Err(JacobiSvdCancelled); }
        let m = a.len();
        assert!(m > 0, "JacobiSvd: A must have at least one row");
        let n = a[0].len();
        assert!(n > 0, "JacobiSvd: A must have at least one column");
        assert!(m >= n, "JacobiSvd: requires m >= n; got m={} n={}", m, n);
        for (i, row) in a.iter().enumerate() {
            assert!(
                row.len() == n,
                "JacobiSvd: A is not rectangular: row 0 has {} cols but row {} has {}",
                n, i, row.len()
            );
        }
        let k = rank.max(1).min(m.min(n));

        // Copy A into column-major flat storage.
        // col j occupies indices [j*m .. j*m + m].
        let mut w = vec![0.0_f32; m * n];
        for i in 0..m {
            for j in 0..n {
                w[j * m + i] = a[i][j];
            }
        }

        // V accumulates right-side rotations (n×n, column-major).
        // Initialised to identity.
        let mut v = vec![0.0_f32; n * n];
        for j in 0..n {
            v[j * n + j] = 1.0;
        }

        let eps: f32 = 1e-9;

        // One-sided TOURNAMENT Jacobi: fixed `sweeps` passes; each sweep walks
        // the round-robin tournament schedule (circle method). Within a round every pair is COLUMN-
        // DISJOINT, so the round's rotations commute exactly — they read and
        // write only their own two columns of W and V — and can execute on any
        // number of threads with BIT-IDENTICAL output (thread-count-independent
        // determinism; serial == parallel). Rounds are barriers: round r+1 sees
        // every rotation of round r. The schedule is a pure integer function of
        // n, pinned by a shared schedule fixture, so every implementation rotates
        // the same pairs in the same round order.
        //
        // WHY: the lexicographic nest is inherently serial (consecutive pairs
        // share a column); the tournament order runs up to n/2 rotations concurrently.
        let rounds = Self::tournament_rounds(n);
        let workers = std::thread::available_parallelism()
            .map(|x| x.get())
            .unwrap_or(1);
        for _ in 0..sweeps {
            if should_cancel() { return Err(JacobiSvdCancelled); }
            for round in &rounds {
                if should_cancel() { return Err(JacobiSvdCancelled); }
                Self::process_round(&mut w, &mut v, m, n, round, workers, eps);
            }
        }

        if should_cancel() { return Err(JacobiSvdCancelled); }

        // Compute singular values σ_j = ||W[:,j]||.
        let mut sigma_all = vec![0.0_f32; n];
        for (j, sigma) in sigma_all.iter_mut().enumerate() {
            let mut norm2: f32 = 0.0;
            let j_base = j * m;
            for i in 0..m {
                let v_val = w[j_base + i];
                norm2 += v_val * v_val;
            }
            *sigma = norm2.sqrt();
        }

        // Sort singular values in non-increasing order (insertion sort,
        // fixed algorithm so ties keep a deterministic order).
        let mut order: Vec<usize> = (0..n).collect();
        for i in 1..n {
            let key = sigma_all[order[i]];
            let key_idx = order[i];
            let mut j = i as isize - 1;
            while j >= 0 && sigma_all[order[j as usize]] < key {
                order[(j + 1) as usize] = order[j as usize];
                j -= 1;
            }
            order[(j + 1) as usize] = key_idx;
        }

        // Build U (m × k) and Vt (k × n) for the top k components.
        // Apply the sign convention.
        let mut u_out: Vec<Vec<f32>> = vec![vec![0.0_f32; k]; m];
        let mut sigma_k: Vec<f32> = vec![0.0_f32; k];
        let mut vt_out: Vec<Vec<f32>> = vec![vec![0.0_f32; n]; k];

        for rank_idx in 0..k {
            let col_idx = order[rank_idx];
            sigma_k[rank_idx] = sigma_all[col_idx];

            // Left singular vector: W[:,col_idx] / sigma.
            let sigma = sigma_all[col_idx];
            let col_base = col_idx * m;
            let u_col: Vec<f32> = if sigma < eps {
                (0..m).map(|i| w[col_base + i]).collect()
            } else {
                (0..m).map(|i| w[col_base + i] / sigma).collect()
            };

            // Sign convention: argmax(|u_i|), force that component positive.
            // Ties broken by lowest index (> not >=).
            let mut max_abs: f32 = 0.0;
            let mut max_idx: usize = 0;
            for (i, &u_i) in u_col.iter().enumerate() {
                let abs_val = if u_i < 0.0 { -u_i } else { u_i };
                if abs_val > max_abs {
                    max_abs = abs_val;
                    max_idx = i;
                }
            }
            let sign_flip: f32 = if u_col[max_idx] < 0.0 { -1.0 } else { 1.0 };

            // Write U rows.
            for i in 0..m {
                u_out[i][rank_idx] = u_col[i] * sign_flip;
            }

            // Right singular vector from V[:,col_idx].
            let v_col_base = col_idx * n;
            for j in 0..n {
                vt_out[rank_idx][j] = v[v_col_base + j] * sign_flip;
            }
        }

        Ok(SvdResult {
            u: u_out,
            singular_values: sigma_k,
            vt: vt_out,
            rank: k,
        })
    }
    /// Execute one tournament round: rotate every (column-disjoint) pair,
    /// fanned across up to `workers` threads. Each rotation reads and writes
    /// ONLY its own two columns of W and V, so any execution order — 1 thread
    /// or 16 — produces the same bits.
    fn process_round(
        w: &mut [f32],
        v: &mut [f32],
        m: usize,
        n: usize,
        pairs: &[(usize, usize)],
        workers: usize,
        eps: f32,
    ) {
        if pairs.is_empty() {
            return;
        }
        // Serial path: one worker, or too little work to amortize a spawn.
        if workers <= 1 || pairs.len() < 2 {
            for &(p, q) in pairs {
                // SAFETY: exclusive &mut borrow — trivially disjoint.
                unsafe { Self::rotate_pair(w.as_mut_ptr(), v.as_mut_ptr(), m, n, p, q, eps) };
            }
            return;
        }
        // Raw-pointer wrapper so scoped worker threads can each mutate their
        // OWN pairs' columns. SAFETY INVARIANT: `tournament_rounds` guarantees
        // the pairs of one round are column-disjoint, and each chunk owns a
        // disjoint subset of pairs, so no two threads ever touch the same
        // f32 — the aliasing rule is upheld by the schedule's construction
        // (asserted by the disjointness unit test).
        struct MatPtr(*mut f32);
        unsafe impl Send for MatPtr {}
        unsafe impl Sync for MatPtr {}
        let wp = MatPtr(w.as_mut_ptr());
        let vp = MatPtr(v.as_mut_ptr());
        // `div_ceil` guarantees chunk_len >= 1. `slice::chunks` then produces
        // exactly ceil(pairs.len() / chunk_len) non-empty chunks and never an
        // out-of-bounds slice, so no trailing worker can overrun the round.
        // The last chunk may be smaller
        // than chunk_len; that is handled correctly by the stdlib.
        let chunk_len = pairs.len().div_ceil(workers.min(pairs.len()));
        std::thread::scope(|scope| {
            for chunk in pairs.chunks(chunk_len) {
                let wp = &wp;
                let vp = &vp;
                scope.spawn(move || {
                    for &(p, q) in chunk {
                        // SAFETY: see MatPtr invariant above.
                        unsafe { Self::rotate_pair(wp.0, vp.0, m, n, p, q, eps) };
                    }
                });
            }
        });
    }

    /// One Jacobi rotation on columns (p, q) of W (m rows) and V (n rows).
    /// Accumulation order, expression trees, and skip threshold are fixed.
    ///
    /// # Safety
    /// `w` must point to n×m f32s (column-major) and `v` to n×n f32s, and no
    /// other thread may concurrently access columns p or q of either — upheld
    /// by the tournament round's column-disjointness.
    unsafe fn rotate_pair(w: *mut f32, v: *mut f32, m: usize, n: usize, p: usize, q: usize, eps: f32) {
        // Compute α = <W[:,p],W[:,p]>, β = <W[:,q],W[:,q]>, γ = <W[:,p],W[:,q]>.
        // Loop nest matches NMF's mat_mul, fixing the accumulation order.
        let mut alpha: f32 = 0.0;
        let mut beta: f32 = 0.0;
        let mut gamma: f32 = 0.0;
        let p_base = p * m;
        let q_base = q * m;
        for i in 0..m {
            let wp = unsafe { *w.add(p_base + i) };
            let wq = unsafe { *w.add(q_base + i) };
            alpha += wp * wp;
            beta += wq * wq;
            gamma += wp * wq;
        }

        // Skip if columns are already orthogonal enough.
        let gamma_abs = if gamma < 0.0 { -gamma } else { gamma };
        let threshold = eps
            * (if alpha < 0.0 { -alpha } else { alpha }).sqrt()
            * (if beta < 0.0 { -beta } else { beta }).sqrt();
        if gamma_abs <= threshold {
            return;
        }

        // Compute Jacobi rotation (c, s).
        let (c, s) = Self::jacobi_cs(alpha, beta, gamma);

        // Apply rotation to columns p and q of W.
        for i in 0..m {
            let wp = unsafe { *w.add(p_base + i) };
            let wq = unsafe { *w.add(q_base + i) };
            unsafe {
                *w.add(p_base + i) = c * wp - s * wq;
                *w.add(q_base + i) = s * wp + c * wq;
            }
        }

        // Apply rotation to V.
        let vp_base = p * n;
        let vq_base = q * n;
        for j in 0..n {
            let vp = unsafe { *v.add(vp_base + j) };
            let vq = unsafe { *v.add(vq_base + j) };
            unsafe {
                *v.add(vp_base + j) = c * vp - s * vq;
                *v.add(vq_base + j) = s * vp + c * vq;
            }
        }
    }
}
