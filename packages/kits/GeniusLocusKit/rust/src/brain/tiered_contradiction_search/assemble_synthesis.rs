// `assemble_synthesis`: the synthesis assembler, with its per-lane promotion
// and backfill step.

use std::collections::HashSet;

use super::{SynthesisAssembly, TierFinding, TierLaneCounts};

/// Assemble the synthesis report from the three lanes' fetched lists.
/// Pure — no I/O, unit-testable on hand-built findings.
///
/// Promotion: a pair present in a higher tier's FETCHED list is
/// removed from every lower tier's candidates. Membership is keyed on
/// the fetched list (not just the returned window) because a
/// tier-1-proven pair is tier-1 CLASS even when the tier-1 section is
/// full — rendering it lower down would misstate its epistemic
/// standing. Tier 2 only loses pairs upward to tier 1; tier 3 loses to
/// both. (With the current single-cue screen a pair cannot sit in both
/// lexical lanes at once — the cue evaluator returns one kind — but
/// the assembler stays generic rather than leaning on that: the
/// tier-2-shadows-tier-3 rule is contract, not coincidence.)
///
/// Backfill: each lower tier then fills to `top_k` from its own
/// over-fetch (the 2×/3× budgets exist for exactly this), and the
/// count of findings that moved up from beyond the first `top_k` ranks
/// is recorded per tier.
///
/// Sections are returned in tier order and NEVER merged into one
/// ranked list: tiers are epistemic classes, and a strong tier-3 never
/// outranks a weak tier-1.
pub fn assemble_synthesis(
    tier1_fetched: Vec<TierFinding>,
    tier2_fetched: Vec<TierFinding>,
    tier3_fetched: Vec<TierFinding>,
    top_k: usize,
) -> SynthesisAssembly {
    // Tier 1 — the promotion target. Fetch budget is exactly top_k,
    // nothing above it removes findings, so the section is the fetched
    // list (defensively re-trimmed) with zero promotion and zero
    // backfill by construction.
    let tier1_fetched_count = tier1_fetched.len();
    let tier1_keys: HashSet<String> =
        tier1_fetched.iter().map(|f| f.pair_key.clone()).collect();
    let tier1: Vec<TierFinding> = tier1_fetched.into_iter().take(top_k).collect();
    let tier1_counts = TierLaneCounts {
        fetched: tier1_fetched_count,
        returned: tier1.len(),
        promoted_away: 0,
        backfilled: 0,
    };

    let mut tier12_keys = tier1_keys.clone();
    tier12_keys.extend(tier2_fetched.iter().map(|f| f.pair_key.clone()));

    let (tier2, tier2_counts) = dedupe_and_backfill(tier2_fetched, &tier1_keys, top_k);
    let (tier3, tier3_counts) = dedupe_and_backfill(tier3_fetched, &tier12_keys, top_k);

    SynthesisAssembly {
        tier1,
        tier2,
        tier3,
        tier1_counts,
        tier2_counts,
        tier3_counts,
    }
}

/// One lower lane's promotion + backfill step. Ranks are the input
/// order (the lane was ranked before trimming); `backfilled` counts
/// survivors whose original rank sat at or beyond `top_k` — the
/// findings the over-fetch existed to hold in reserve.
fn dedupe_and_backfill(
    fetched: Vec<TierFinding>,
    promoted_keys: &HashSet<String>,
    top_k: usize,
) -> (Vec<TierFinding>, TierLaneCounts) {
    let fetched_count = fetched.len();
    let mut promoted_away = 0usize;
    let mut kept: Vec<(usize, TierFinding)> = Vec::new();
    for (rank, finding) in fetched.into_iter().enumerate() {
        if promoted_keys.contains(&finding.pair_key) {
            promoted_away += 1;
        } else {
            kept.push((rank, finding));
        }
    }
    kept.truncate(top_k);
    let backfilled = kept.iter().filter(|(rank, _)| *rank >= top_k).count();
    let returned: Vec<TierFinding> = kept.into_iter().map(|(_, f)| f).collect();
    let counts = TierLaneCounts {
        fetched: fetched_count,
        returned: returned.len(),
        promoted_away,
        backfilled,
    };
    (returned, counts)
}
