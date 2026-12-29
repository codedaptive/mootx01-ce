// NeuronKit+ReductionRerank.swift
//
// The set-level MMR and assembly passes of the reduce over a `NeuronKit.ReductionComposition` (ReductionComposition.swift).

import Foundation

extension NeuronKit {
    /// Content-shingle MMR diversity re-rank over an already-relevance-ordered
    /// pool. Relevance is the pool POSITION (1.0 at the front, decaying to 0 at
    /// the back) — the composition has already ranked by precision, so MMR here
    /// trades that precision order against content diversity rather than
    /// recomputing relevance. Similarity is the 3-gram shingle Jaccard the rest
    /// of NeuronKit uses (vector-free, B-1). Deterministic: ties resolve to the
    /// earlier pool position.
    ///
    /// `MMR(i) = λ · relevance(i) − (1−λ) · maxSim(i, selected)`.
    static func mmrDiversityRerank(
        _ pool: [ReductionCandidate],
        lambda: Double
    ) -> [ReductionCandidate] {
        let n = pool.count
        guard n > 1 else { return pool }
        // Guard NaN: IEEE 754 comparisons with NaN always return false, so a NaN
        // lambda passes through min/max unchanged and then propagates to every MMR
        // score, making all scores NaN. NaN > -inf is false, so bestIdx stays -1
        // and the pool loop writes out-of-bounds. Default NaN to 0.5 (equal weight
        // between relevance and diversity — the neutral MMR operating point).
        let lam = lambda.isNaN ? 0.5 : min(max(lambda, 0), 1)

        // Position-derived relevance: front of the pool is most relevant.
        // relevance(i) = (n - i) / n, in (0, 1], strictly decreasing.
        let relevance = (0..<n).map { Double(n - $0) / Double(n) }

        var selected: [Int] = []
        selected.reserveCapacity(n)
        var isSelected = [Bool](repeating: false, count: n)
        var maxSim = [Double](repeating: 0, count: n)

        while selected.count < n {
            var bestIdx = -1
            var bestScore = -Double.infinity
            for i in 0..<n where !isSelected[i] {
                let score = lam * relevance[i] - (1 - lam) * maxSim[i]
                // Strict `>` plus ascending scan = earliest-position tie-break.
                if score > bestScore {
                    bestScore = score
                    bestIdx = i
                }
            }
            isSelected[bestIdx] = true
            selected.append(bestIdx)
            // Fold the pick into every remaining candidate's running max sim.
            let pickContent = pool[bestIdx].content
            for i in 0..<n where !isSelected[i] {
                let sim = Double(HybridRecallEngine.shingleSimilarity(pool[i].content, pickContent))
                if sim > maxSim[i] { maxSim[i] = sim }
            }
        }
        return selected.map { pool[$0] }
    }

    /// SPLIT-FACT ASSEMBLY EXPANSION. A split fact lives in two records
    /// linked by a shared reference code (`REF-NNNN`): one half states the fact
    /// exists under a code, the other holds the value keyed by the same code.
    /// Answering the query needs BOTH, but only one half ranks for the query —
    /// so a pure re-rank cannot complete the answer; the partner must be PULLED
    /// IN. This pass scans the ranked pool in order and, for each candidate
    /// carrying a reference code, promotes the FIRST not-yet-emitted partner
    /// record sharing that code to immediately follow it. The result is the same
    /// candidates, re-ordered so every split pair is adjacent and inside the
    /// bounded window — a recall EXPANSION over the surfaced set, not a score.
    ///
    /// Mechanism scope (honest flag): this links partners by the REF token
    /// carried in CONTENT, which is the join for free-text references. The
    /// substrate also models
    /// explicit links as Tunnel edges (`sourceDrawerId → targetDrawerId`); a
    /// tunnel-driven expansion that follows those edges (pulling a partner that
    /// shares NO token with the query) is not implemented here — this pass sees only what the reduction pool carries, and the pool
    /// has no tunnel edges. For the token-linked split it is complete.
    ///
    /// Deterministic: a single stable forward scan; ties (a code with several
    /// candidate partners) resolve to the earliest-ranked partner. Idempotent —
    /// re-running over an already-assembled pool is a no-op.
    static func assemblyExpand(_ pool: [ReductionCandidate]) -> [ReductionCandidate] {
        let n = pool.count
        guard n > 1 else { return pool }

        // Precompute each candidate's reference codes (most carry none).
        let codes: [Set<String>] = pool.map { referenceCodes(in: $0.content) }

        var emitted = [Bool](repeating: false, count: n)
        var out: [ReductionCandidate] = []
        out.reserveCapacity(n)

        for i in 0..<n {
            if emitted[i] { continue }
            emitted[i] = true
            out.append(pool[i])
            guard !codes[i].isEmpty else { continue }
            // Pull the first not-yet-emitted partner sharing any of i's codes,
            // scanning forward from the front so the earliest-ranked partner
            // wins deterministically.
            for j in 0..<n where !emitted[j] && j != i {
                if !codes[i].isDisjoint(with: codes[j]) {
                    emitted[j] = true
                    out.append(pool[j])
                    break
                }
            }
        }
        return out
    }

    /// Extract reference codes of the form `REF-NNNN` (case-insensitive `ref`
    /// prefix, a hyphen, then digits) from `content`. The split-fact join key.
    /// Returns a set so a record naming several codes links to each partner.
    /// Pure and deterministic; uses Unicode `isLetter`/`isNumber` character
    /// properties (not ASCII-restricted).
    static func referenceCodes(in content: String) -> Set<String> {
        guard !content.isEmpty else { return [] }
        var codes: Set<String> = []
        // Token scan: split on non-alphanumeric-and-non-hyphen, keep tokens that
        // look like ref-<digits>. Folded to lowercase so REF-0042 == ref-0042.
        let tokens = content.lowercased().split { !$0.isLetter && !$0.isNumber && $0 != "-" }
        for token in tokens {
            guard token.hasPrefix("ref-") else { continue }
            let suffix = token.dropFirst(4)
            if !suffix.isEmpty && suffix.allSatisfy({ $0.isNumber }) {
                codes.insert(String(token))
            }
        }
        return codes
    }
}
