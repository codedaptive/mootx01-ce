// codechi:test rit
// GroundedSynthesis scoring-evidence gate: on an estate with no scoring
// providers, hybrid grounding matches lexical-only grounding.
use crate::grounded_synthesis::run_grounded_synthesis;
use crate::grounded_synthesis::support::{NOW, coord_with_rows, empty_names, unconfirmed};
use neuron_kit::RecallFrameTuning;

// GS-5: the scoring-evidence gate, degraded case. This in-memory estate has no
// scoring providers, so every lane-B hit is bitmap-only (ordered by recency,
// not relevance) and the gate drops them all. Hybrid grounding must then match
// lexical-only grounding exactly: one term-matched drawer, leading. A degraded
// scored lane must never carry recency ordering in as relevance. The live-lane
// reach guarantee (non-term rows admitted below term matches) needs scoring
// providers, so the live product tests it, not this suite.
#[test]
fn gs5_scored_lane_degraded_contract_equals_lexical_only() {
    let (coord, h) = coord_with_rows(&[
        "daguerreotype vintage cameras photography collection", // matches cue terms
        "modern digital exhibition display",                    // 0 term matches
        "contemporary art installation space",                  // 0 term matches
    ]);
    let cue_terms = vec![
        "daguerreotype".to_string(),
        "vintage".to_string(),
        "cameras".to_string(),
    ];

    let lexical_only = run_grounded_synthesis(
        &coord, &h, unconfirmed(), RecallFrameTuning::default(), NOW,
        &empty_names(), &cue_terms, Some(20), None,
    )
    .expect("lexical-only run");
    let hybrid_degraded = run_grounded_synthesis(
        &coord, &h, unconfirmed(), RecallFrameTuning::default(), NOW,
        &empty_names(), &cue_terms, Some(20),
        Some("daguerreotype vintage cameras"),
    )
    .expect("hybrid run on a no-provider estate");

    assert_eq!(
        hybrid_degraded.drawer_count, lexical_only.drawer_count,
        "a degraded scored lane must not change the pool"
    );
    assert_eq!(
        hybrid_degraded.drawer_count, 1,
        "only the term match feeds synthesis on a degraded estate"
    );
    let first = hybrid_degraded
        .context
        .key_insights
        .first()
        .cloned()
        .unwrap_or_default();
    assert!(
        first.contains("daguerreotype"),
        "the term match must lead; key_insights[0]={first}"
    );
}
