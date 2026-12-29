// GLKResultsPackager+computeSignals.swift
//
// Part of the post-recall packager; GLKResultsPackager.swift's header gives
// the design constraints, response levels, confidence gate and row cutoff.

import Foundation
import LocusKit

extension GLKResultsPackager {
    /// Compute the four gate signals from the recall result and answer text.
    func computeSignals(
        result: GLKRecallResult,
        composedAnswer: String?,
        thresholds: PackagerThresholds
    ) -> GLKConfidenceSignals {
        let hits = result.hits

        // m1: top-margin = (score[0] − score[1]) / max(score[0], ε)
        let m1: Double
        if hits.count >= 2 {
            let s0 = Double(hits[0].score.final)
            let s1 = Double(hits[1].score.final)
            let denom = max(s0, 1e-9)
            m1 = (s0 - s1) / denom
        } else if hits.count == 1 {
            m1 = 1.0  // Single hit: max margin.
        } else {
            m1 = 0.0  // No hits.
        }

        // scored: the SpanRerankHit of every hit in hits.prefix(10) that carries
        // one, in returned order. Used for m2 (footrule agreement) and m3 (spread).
        let scored = hits.prefix(10).compactMap { $0.spanHit }

        // m2: normalised Spearman footrule agreement between the lexical and span
        // order of span-scored hits. 1.0 = both orders agree; 0.0 = reversed.
        let m2 = spanRerankAgreement(Array(scored))

        // m3: population std deviation of span cosines over span-scored hits in
        // the top-10. A result with no hits reads 0.0; a single hit reads 1.0
        // so a lone result is never penalised by the WEAK gate for lacking spread.
        // Multiple hits with fewer than 2 span-scored reads 0.0 (no usable signal
        // from the encoder), which may trigger the WEAK gate.
        let m3: Double
        if hits.isEmpty {
            m3 = 0.0
        } else if hits.count == 1 {
            m3 = 1.0
        } else {
            m3 = spanCosineSpread(Array(scored))
        }

        // m4: word-boundary containment of the composed answer in the top
        // citation's content. Returns true when at least 60% of the answer's
        // distinctive words appear in the top hit's content.
        // Uses the same word-boundary primitive as the judge-audit checker.
        let m4: Bool
        if let text = composedAnswer, !text.isEmpty,
           let topContent = hits.first?.drawer?.content, !topContent.isEmpty {
            m4 = wordBoundaryContains(answer: text, inSource: topContent)
        } else {
            // No answer or no top content: containment undefined → false.
            m4 = false
        }

        // Round margin and laneAgreement to 2 decimals for token economy
        // (spec §5). denseSpread is also rounded; containment is boolean.
        let round2 = { (v: Double) -> Double in
            (v * 100).rounded() / 100
        }
        return GLKConfidenceSignals(
            margin: round2(m1),
            laneAgreement: round2(m2),
            denseSpread: round2(m3),
            containment: m4
        )
    }

    /// Normalised Spearman footrule agreement between the lexical order and the
    /// span order of `scored`. Returns 1.0 when both orders agree exactly, 0.0
    /// when they are completely reversed.
    ///
    /// Lexical order: sorted by `bm25Rank` ascending.
    /// Span order: sorted by `cosine` descending, ties broken by `bm25Rank` ascending.
    /// Footrule: sum over lexical-enumerated index i of |i - posSpan[itemID]|.
    /// Maximum footrule for n items: (n * n) / 2 (integer division).
    /// Result: 1.0 - footrule / maximum.
    private func spanRerankAgreement(_ scored: [SpanRerankHit]) -> Double {
        let n = scored.count
        guard n > 0 else { return 0.0 }
        guard n > 1 else { return 1.0 }
        let lexical = scored.sorted { $0.bm25Rank < $1.bm25Rank }
        let span = scored.sorted { a, b in
            if a.cosine != b.cosine { return a.cosine > b.cosine }
            return a.bm25Rank < b.bm25Rank
        }
        var posS: [String: Int] = [:]
        for (i, hit) in span.enumerated() { posS[hit.itemID] = i }
        let footrule = lexical.enumerated().reduce(0) { acc, pair in
            let (i, hit) = pair
            return acc + abs(i - (posS[hit.itemID] ?? 0))
        }
        let maximum = (n * n) / 2
        return 1.0 - Double(footrule) / Double(maximum)
    }

    /// Population std deviation of the span cosines over `scored`.
    ///
    /// Returns 0.0 when `scored` has fewer than 2 entries (no usable spread).
    /// Formula: sqrt(sum((x - mean)^2) / n).
    private func spanCosineSpread(_ scored: [SpanRerankHit]) -> Double {
        guard scored.count >= 2 else { return 0.0 }
        let values = scored.map { Double($0.cosine) }
        let mean = values.reduce(0, +) / Double(values.count)
        let variance = values.map { pow($0 - mean, 2) }.reduce(0, +) / Double(values.count)
        return variance.squareRoot()
    }
}
