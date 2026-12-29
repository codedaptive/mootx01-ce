// JacobiSVD+TournamentRounds.swift
//
// The parallel-Jacobi round schedule of `JacobiSVD` (JacobiSVD.swift).

import Foundation
import SubstrateKernel

extension JacobiSVD {
    // MARK: - Tournament schedule (the parallel-Jacobi contract)

    /// Round-robin tournament schedule for `n` columns (the classic circle
    /// method). Returns `t-1` rounds (t = n rounded up to even); each round is
    /// a set of COLUMN-DISJOINT (p, q) pairs with p < q, and across a full
    /// cycle every unordered pair appears EXACTLY once. Pure integer function
    /// of `n` — no floats, nothing that can drift.
    /// Pairs within a round are sorted (deterministic serial-order definition;
    /// execution order within a round is irrelevant — the pairs are disjoint).
    public static func tournamentRounds(_ n: Int) -> [[(p: Int, q: Int)]] {
        guard n >= 2 else { return [] }
        // Odd n: add a phantom "bye" column at index t-1; pairs touching it
        // are skipped, leaving that column idle for the round.
        let t = n % 2 == 0 ? n : n + 1
        let roundCount = t - 1
        let half = t / 2
        var out: [[(p: Int, q: Int)]] = []
        out.reserveCapacity(roundCount)
        for r in 0..<roundCount {
            var pairs: [(p: Int, q: Int)] = []
            pairs.reserveCapacity(half)
            for k in 0..<half {
                let a: Int
                let b: Int
                if k == 0 {
                    // The fixed pivot (t-1) plays the rotating index.
                    a = t - 1
                    b = r % (t - 1)
                } else {
                    a = (r + k) % (t - 1)
                    b = ((r + t - 1) - k) % (t - 1)
                }
                if a >= n || b >= n { continue }  // bye pair (odd n)
                pairs.append(a < b ? (a, b) : (b, a))
            }
            pairs.sort { $0.p != $1.p ? $0.p < $1.p : $0.q < $1.q }
            out.append(pairs)
        }
        return out
    }
}
