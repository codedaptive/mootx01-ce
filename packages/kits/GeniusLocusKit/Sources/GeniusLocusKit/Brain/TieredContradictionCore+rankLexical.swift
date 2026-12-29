import Foundation
import LocusKit
import SubstrateML

extension TieredContradictionCore {
    /// Rank a lexical lane (tier 2 or 3): cue score descending —
    /// stronger cues first — with `pairKey` ascending as the
    /// deterministic tie-break. The retrieval pass's iteration order
    /// is NOT deterministic (see `ContradictionCandidateSet.pairs`);
    /// this sort is what makes the report reproducible.
    public static func rankLexical(_ findings: [TierFinding]) -> [TierFinding] {
        findings.sorted {
            let s0 = $0.score ?? 0
            let s1 = $1.score ?? 0
            if s0 != s1 { return s0 > s1 }
            return $0.pairKey < $1.pairKey
        }
    }
}
