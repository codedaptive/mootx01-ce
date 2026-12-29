// MaxSimScorer.swift
//
// Exact-A (exhaustive) binary MaxSim scorer.
//
// Implements binary ColBERT MaxSim late interaction (retrieval algorithms
// reference §3.B, Exact-A definition) over 256-bit SimHash Engram tokens:
//
//   MaxSim(Q, D) = Σ_{q ∈ Q} ( 256 − min_{d ∈ D} hamming(q, d) )
//
// The computation is exhaustive: for every query token, every document token
// is compared. "Exhaustive" is the correctness guarantee — no document is
// skipped, no candidate pruning is applied. Documents are ranked by MaxSim
// descending, ties broken by itemID ascending. This tie-break is MaxSim's
// own: MaxSim hits carry no vecHash, so the k-NN engines' (vecHash, key)
// rule does not apply here.
//
// SCOPE (read before modifying):
//   This file and MaxSimScorer+Scoring.swift implement Exact-A only. The
//   MIH-accelerated two-stage variant (Exact-B) and MIH-based candidate
//   generation are explicitly out of scope here. Exact-A scores every
//   document in the input set.
//
// I-7 (arch spec §3.1, §3.4): ALL Hamming distances go through EngramLib
// (which routes to SubstrateKernel). There is no XOR/popcount in either file.
// A raw popcount here would bypass the four-way conformance gate.
//
// Determinism (retrieval algorithms reference §3.C):
//   1. Token similarity is integer: 256 − hamming(q, d). No floats.
//   2. Inner reduction is min over hamming. Min ties are value-irrelevant
//      (we only need the minimal distance, not which token achieved it).
//   3. Query-token iteration order is input order (fixed for trace
//      reproducibility; integer addition is commutative so the score value
//      is independent of query-token order).
//   4. Documents are iterated in sorted ascending itemID order.
//   5. Result ordering: (score DESC, itemID ASC), truncated to k.
//   6. Integer arithmetic only. No floats anywhere on this path.
//
// Thread-safety: MaxSimScorer is a pure value type (struct). Its state is
// an EngramLib.Session used for kernel reuse. The session is Sendable.
// The scorer is Sendable.

import Foundation
import MootProductIdentity
import EngramLib
import OSLog

// MARK: - MaxSimScorer

/// Exact-A binary ColBERT MaxSim scorer.
///
/// Computes MaxSim(Q, D) = Σ_{q ∈ Q}(256 − min_{d ∈ D} hamming(q, d))
/// exhaustively over every document supplied in the input set. Every
/// document is scored; no candidate pruning is applied.
///
/// This scorer is the conformance reference. Any accelerated
/// variant (MIH-pruned Stage-1, Exact-B bound pruning) must produce
/// results identical to this scorer — it is the oracle.
///
/// Example:
/// ```swift
/// let scorer = MaxSimScorer()
/// let results = scorer.score(
///     queryTokens: [tokenA, tokenB],
///     documents: ["doc1": [tok1, tok2], "doc2": [tok3]],
///     k: 10
/// )
/// // results[0] is the highest-MaxSim document.
/// ```
public struct MaxSimScorer: Sendable {

    // MARK: - State

    /// Kernel session reused across all distance calls within a score() call.
    ///
    /// The session holds EngramLib's shared kernel, chosen once per process
    /// on first use. It is Sendable and safe to share across tasks.
    let session: EngramLib.Session

    // MARK: - Init

    /// Creates a scorer using EngramLib's shared kernel, chosen once per
    /// process on first use and reused for distance calls in score().
    public init() {
        self.session = EngramLib.session()
    }
}
