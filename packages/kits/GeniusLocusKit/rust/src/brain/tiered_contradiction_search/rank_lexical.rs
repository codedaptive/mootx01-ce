// `rank_lexical`: ranks a lexical lane by cue score, then pair key.

use super::TierFinding;

/// Rank a lexical lane (tier 2 or 3): cue score descending — stronger
/// cues first — with `pair_key` ascending as the deterministic
/// tie-break. The retrieval pass's iteration order is NOT
/// deterministic; this sort is what makes the report reproducible.
/// Cue scores are always finite (the screen produces bounded [0, 1]
/// values), so the partial comparison's fallback to Equal is inert.
pub fn rank_lexical(mut findings: Vec<TierFinding>) -> Vec<TierFinding> {
    findings.sort_by(|a, b| {
        let sa = a.score.unwrap_or(0.0);
        let sb = b.score.unwrap_or(0.0);
        sb.partial_cmp(&sa)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.pair_key.cmp(&b.pair_key))
    });
    findings
}
