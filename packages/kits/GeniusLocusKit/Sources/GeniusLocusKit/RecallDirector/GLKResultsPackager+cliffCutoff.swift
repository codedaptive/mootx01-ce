// GLKResultsPackager+cliffCutoff.swift
//
// Part of the post-recall packager; GLKResultsPackager.swift's header gives
// the design constraints, response levels, confidence gate and row cutoff.

import Foundation
import LocusKit

extension GLKResultsPackager {
    /// Select rows by the score-cliff cutoff (spec §6).
    ///
    /// Include rows until score(i) − score(i+1) ≥ c × (score(1) − score(k)),
    /// bounded by [k_min, k_max]. Flat curves send k_max rows; cliffed curves
    /// stop at the cliff.
    func cliffCutoff(
        hits: [RecallHit],
        thresholds: PackagerThresholds
    ) -> [RecallHit] {
        let n = hits.count
        guard n > 0 else { return [] }

        let kMin = max(1, thresholds.kMin)
        let kMax = min(n, thresholds.kMax)
        guard kMin <= kMax else { return Array(hits.prefix(max(1, kMin))) }

        // Reference spread: score(1) − score(k_max).
        let s0 = Double(hits[0].score.final)
        let sK = Double(hits[min(kMax, n) - 1].score.final)
        let spread = s0 - sK
        let threshold = thresholds.c * max(spread, 1e-9)

        // Walk from kMin to kMax, stopping at the first cliff.
        var cutoff = min(kMin, n)
        for i in kMin..<kMax {
            guard i + 1 < n else {
                cutoff = i + 1
                break
            }
            let gap = Double(hits[i].score.final) - Double(hits[i + 1].score.final)
            if gap >= threshold {
                cutoff = i + 1
                break
            }
            cutoff = i + 1
        }
        return Array(hits.prefix(min(cutoff, kMax)))
    }
}
