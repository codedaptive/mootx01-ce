// codechi:test rit
// Tests of the lane rankings: lexical by score then pair key, tier 1 by
// newest endpoint with unresolved endpoints last.

use std::collections::HashMap;

use super::test_support::{lexical, proven_pair};
use super::*;

#[test]
fn rank_lexical_orders_by_score_then_pair_key() {
    let low = lexical(ContradictionTier::LexicalValue, "cccc", "dddd", 0.50);
    let high_a = lexical(ContradictionTier::LexicalValue, "aaaa", "bbbb", 0.90);
    let high_b = lexical(ContradictionTier::LexicalValue, "eeee", "ffff", 0.90);
    let ranked = rank_lexical(vec![low.clone(), high_b.clone(), high_a.clone()]);
    assert_eq!(ranked, vec![high_a.clone(), high_b.clone(), low.clone()]);
    // Deterministic: input permutation cannot change the output.
    assert_eq!(rank_lexical(vec![high_b, low, high_a]), ranked);
}

#[test]
fn rank_tier1_newest_endpoint_first_result_id_ties_unresolved_last() {
    let older = proven_pair("Sarah Chen C0", "d1", "d2");
    let newer = proven_pair("Noor Haddad C1", "d3", "d4");
    let unresolved = proven_pair("Kim Osei C2", "d5", "d6");
    // The MAX endpoint decides: d2 is old but d1 is not — the
    // pair's most recent endpoint event is what "newest" means.
    let events: HashMap<String, i64> = [
        ("d1".to_string(), 2_000),
        ("d2".to_string(), 100),
        ("d3".to_string(), 3_000),
        ("d4".to_string(), 100),
        // d5/d6 absent: no resolvable endpoint → ranks oldest.
    ]
    .into();
    let ranked = rank_and_trim_tier1(
        &[unresolved.clone(), older.clone(), newer.clone()],
        &events,
        10,
    );
    assert_eq!(ranked.len(), 3);
    assert_eq!(ranked[0].result_id.as_deref(), Some(newer.outcome.result_id.as_str()));
    assert_eq!(ranked[1].result_id.as_deref(), Some(older.outcome.result_id.as_str()));
    assert_eq!(
        ranked[2].result_id.as_deref(),
        Some(unresolved.outcome.result_id.as_str())
    );
    // The tier-1 shape: typed fields populated, lexical fields
    // None, ceiling carried through unchanged.
    assert_eq!(ranked[0].tier, ContradictionTier::TypedProven);
    assert_eq!(ranked[0].score, None);
    assert_eq!(ranked[0].cue_kind, None);
    assert_eq!(ranked[0].rule_id.as_deref(), Some(newer.outcome.rule_id.as_str()));
    assert_eq!(
        ranked[0].coordinate_digest.as_deref(),
        Some(newer.outcome.coordinate_digest().as_str())
    );
    assert_eq!(
        ranked[0].sensitivity_ceiling_raw,
        Some(newer.sensitivity_ceiling_raw)
    );

    // Trim respects top_k.
    let trimmed = rank_and_trim_tier1(&[unresolved.clone(), older.clone(), newer.clone()], &events, 1);
    assert_eq!(trimmed.len(), 1);
    assert_eq!(trimmed[0].result_id.as_deref(), Some(newer.outcome.result_id.as_str()));

    // Equal recency: result_id ascending decides, deterministically.
    let flat: HashMap<String, i64> = ["d1", "d2", "d3", "d4", "d5", "d6"]
        .iter()
        .map(|d| (d.to_string(), 500))
        .collect();
    let tied = rank_and_trim_tier1(&[newer, unresolved, older], &flat, 10);
    let ids: Vec<&str> = tied.iter().filter_map(|f| f.result_id.as_deref()).collect();
    let mut sorted = ids.clone();
    sorted.sort();
    assert_eq!(ids, sorted);
}
