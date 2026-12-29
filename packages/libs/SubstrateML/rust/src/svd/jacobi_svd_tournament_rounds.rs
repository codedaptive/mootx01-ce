// svd/jacobi_svd_tournament_rounds.rs
//
// The parallel-Jacobi round schedule of `JacobiSvd`: `tournament_rounds`.
// Mirrors JacobiSVD+TournamentRounds.swift.

use super::JacobiSvd;

impl JacobiSvd {
    /// Round-robin tournament schedule for `n` columns (the classic circle
    /// method). Returns `t-1` rounds (t = n rounded up to even); each round is
    /// a set of COLUMN-DISJOINT (p, q) pairs with p < q, and across a full
    /// cycle every unordered pair appears EXACTLY once. Pure integer function
    /// of `n` — no floats, nothing that can drift — pinned by a shared schedule
    /// fixture, so every implementation walks the identical rotation order by
    /// construction. Pairs within a round are sorted (deterministic
    /// serial-order definition; execution order within a round is irrelevant
    /// because the pairs are disjoint).
    pub fn tournament_rounds(n: usize) -> Vec<Vec<(usize, usize)>> {
        if n < 2 {
            return Vec::new();
        }
        // Odd n: add a phantom "bye" column at index t-1; pairs touching it
        // are skipped, leaving that column idle for the round.
        let t = if n % 2 == 0 { n } else { n + 1 };
        let rounds = t - 1;
        let half = t / 2;
        let mut out: Vec<Vec<(usize, usize)>> = Vec::with_capacity(rounds);
        for r in 0..rounds {
            let mut pairs: Vec<(usize, usize)> = Vec::with_capacity(half);
            for k in 0..half {
                let (a, b) = if k == 0 {
                    // The fixed pivot (t-1) plays the rotating index.
                    (t - 1, r % (t - 1))
                } else {
                    ((r + k) % (t - 1), ((r + t - 1) - k) % (t - 1))
                };
                if a >= n || b >= n {
                    continue; // bye pair (odd n)
                }
                let (p, q) = if a < b { (a, b) } else { (b, a) };
                pairs.push((p, q));
            }
            pairs.sort_unstable();
            out.push(pairs);
        }
        out
    }
}
