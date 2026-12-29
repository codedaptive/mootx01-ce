// codechi:test rit
// Tests of the synthesis assembler: promotion, tier-2 shadowing, case-crossing
// dedup, backfill exhaustion, window caps and determinism.

use super::test_support::{lexical, typed};
use super::*;

#[test]
fn assembler_promotes_to_highest_tier_and_backfills() {
    let x = typed("aaaa", "bbbb", "r-x");
    let x_as_t3 = lexical(ContradictionTier::LexicalValue, "aaaa", "bbbb", 0.95);
    let y = lexical(ContradictionTier::LexicalValue, "cccc", "dddd", 0.80);
    let z = lexical(ContradictionTier::LexicalValue, "eeee", "ffff", 0.70);

    let assembly = assemble_synthesis(
        vec![x.clone()],
        vec![],
        vec![x_as_t3, y.clone(), z.clone()],
        2,
    );

    // The pair appears ONLY at tier 1.
    assert_eq!(assembly.tier1, vec![x.clone()]);
    assert!(!assembly.tier3.iter().any(|f| f.pair_key == x.pair_key));
    // Tier 3 backfilled to top_k from its over-fetch: z (rank 2,
    // at or beyond top_k=2) moved up into the window.
    assert_eq!(assembly.tier3, vec![y, z]);
    assert_eq!(
        assembly.tier3_counts,
        TierLaneCounts { fetched: 3, returned: 2, promoted_away: 1, backfilled: 1 }
    );
    assert_eq!(
        assembly.tier1_counts,
        TierLaneCounts { fetched: 1, returned: 1, promoted_away: 0, backfilled: 0 }
    );
}

#[test]
fn assembler_tier2_shadows_tier3() {
    let w2 = lexical(ContradictionTier::LexicalStructural, "aaaa", "bbbb", 0.60);
    let w3 = lexical(ContradictionTier::LexicalValue, "aaaa", "bbbb", 0.90);
    let v = lexical(ContradictionTier::LexicalValue, "cccc", "dddd", 0.50);
    let assembly = assemble_synthesis(vec![], vec![w2.clone()], vec![w3, v.clone()], 1);
    assert_eq!(assembly.tier2, vec![w2]);
    assert_eq!(assembly.tier3, vec![v]);
    assert_eq!(assembly.tier3_counts.promoted_away, 1);
    assert_eq!(assembly.tier3_counts.backfilled, 1);
}

/// Tier-1 endpoints in UPPERCASE and tier-3 endpoints in lowercase are
/// still the same logical pair, and still promoted.
#[test]
fn assembler_promotion_matches_across_case() {
    let upper = typed("AAAA-1111", "BBBB-2222", "r-upper");
    let lower = lexical(ContradictionTier::LexicalValue, "aaaa-1111", "bbbb-2222", 0.9);
    let assembly = assemble_synthesis(vec![upper.clone()], vec![], vec![lower], 5);
    assert_eq!(assembly.tier1, vec![upper]);
    assert!(assembly.tier3.is_empty());
    assert_eq!(assembly.tier3_counts.promoted_away, 1);
}

#[test]
fn assembler_backfill_exhaustion_reports_shorter_section() {
    let x = typed("aaaa", "bbbb", "r-x");
    let x_as_t3 = lexical(ContradictionTier::LexicalValue, "aaaa", "bbbb", 0.95);
    let assembly = assemble_synthesis(vec![x], vec![], vec![x_as_t3], 3);
    assert!(assembly.tier3.is_empty());
    assert_eq!(
        assembly.tier3_counts,
        TierLaneCounts { fetched: 1, returned: 0, promoted_away: 1, backfilled: 0 }
    );
    // Tier 2 was genuinely empty — zero everything, no invention.
    assert_eq!(assembly.tier2_counts, TierLaneCounts::default());
}

#[test]
fn assembler_sections_never_exceed_top_k() {
    let fetched: Vec<TierFinding> = (0..4)
        .map(|i| {
            lexical(
                ContradictionTier::LexicalStructural,
                &format!("a{i}"),
                &format!("b{i}"),
                0.9 - i as f32 * 0.1,
            )
        })
        .collect();
    let assembly = assemble_synthesis(vec![], fetched.clone(), vec![], 2);
    assert_eq!(assembly.tier2, fetched[..2].to_vec());
    assert_eq!(
        assembly.tier2_counts,
        TierLaneCounts { fetched: 4, returned: 2, promoted_away: 0, backfilled: 0 }
    );
}

#[test]
fn assembler_is_deterministic() {
    let t1 = vec![typed("aaaa", "bbbb", "r-1")];
    let t2 = vec![lexical(ContradictionTier::LexicalStructural, "cccc", "dddd", 0.6)];
    let t3 = vec![
        lexical(ContradictionTier::LexicalValue, "aaaa", "bbbb", 0.9),
        lexical(ContradictionTier::LexicalValue, "eeee", "ffff", 0.5),
    ];
    let first = assemble_synthesis(t1.clone(), t2.clone(), t3.clone(), 2);
    let second = assemble_synthesis(t1, t2, t3, 2);
    assert_eq!(first, second);
}
