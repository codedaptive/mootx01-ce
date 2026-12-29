// codechi:test rit
// GroundedSynthesis recall and pool cap: recalled rows feed synthesis, an
// empty estate yields an empty document, the cap truncates after rerank, a
// zero cap is rejected and a huge cap does not truncate.
use crate::error::{RecipeError, RecipeRunError};
use crate::grounded_synthesis::run_grounded_synthesis;
use crate::grounded_synthesis::support::{NOW, coord_with_rows, empty_names, unconfirmed};
use neuron_kit::RecallFrameTuning;

// GS-1: recall the captured rows over the GLK verb, rerank, and synthesize a
// grounded document. drawer_count equals the recalled set, and the document
// is populated.
#[test]
fn gs1_recall_and_synthesize_runs() {
    let (coord, h) = coord_with_rows(&[
        "the cat sat on the mat",
        "a dog ran in the park",
        "cats and dogs are pets",
    ]);
    let out =
        run_grounded_synthesis(&coord, &h, unconfirmed(), RecallFrameTuning::default(), NOW, &empty_names(), &[], None, None)
            .expect("run");
    assert_eq!(out.drawer_count, 3, "all recalled rows feed synthesis");
    assert!(
        !out.context.summary.is_empty(),
        "a grounded document is produced"
    );
    // Active recalled rows are currently believed, so the success rate is full.
    assert_eq!(out.context.success_rate, 1.0);
}

// GS-2: an empty estate recalls nothing. Synthesis still yields a well-formed
// (empty) document, with no special case and no panic.
#[test]
fn gs2_empty_estate_yields_empty_document() {
    let (coord, h) = coord_with_rows(&[]);
    let out =
        run_grounded_synthesis(&coord, &h, unconfirmed(), RecallFrameTuning::default(), NOW, &empty_names(), &[], None, None)
            .expect("run");
    assert_eq!(out.drawer_count, 0);
    assert!(out.context.patterns.is_empty());
}

// GS-4: the cap truncates after rerank. The most cue-relevant drawer survives,
// not the most recent.
#[test]
fn gs4_cap_truncates_after_rerank() {
    // First captured (oldest): matches all three cue terms.
    // Second and third (newer): match none.
    // With cap=1 the oldest (most cue-relevant) drawer must feed synthesis.
    let (coord, h) = coord_with_rows(&[
        "daguerreotype vintage cameras photography collection", // oldest, 3 matches
        "modern digital exhibition display",                    // newer, 0 matches
        "contemporary art installation space",                  // newest, 0 matches
    ]);
    let cue_terms = vec![
        "daguerreotype".to_string(),
        "vintage".to_string(),
        "cameras".to_string(),
    ];
    let out = run_grounded_synthesis(
        &coord,
        &h,
        unconfirmed(),
        RecallFrameTuning::default(),
        NOW,
        &empty_names(),
        &cue_terms,
        Some(1),
        None,
    )
    .expect("run");

    assert_eq!(out.drawer_count, 1, "cap 1 must truncate to exactly 1 drawer");
    // The surviving drawer must be the cue-matched one. synthesize takes its
    // excerpts from the first rows in stream order.
    let insight = out.context.key_insights.first().cloned().unwrap_or_default();
    assert!(
        insight.contains("daguerreotype"),
        "the cue-relevant drawer must survive the cap; key_insights[0]={insight}"
    );
}

// GS-6: zero cap is rejected at the public boundary with `RecipeError::InvalidCap`.
// `usize` rules out negatives, so `Some(0)` is the value that would otherwise
// silently produce an empty synthesis set.
#[test]
fn gs6_zero_cap_returns_invalid_cap_error() {
    let (coord, h) = coord_with_rows(&[
        "polar bear tracking in the arctic",
        "penguin migration patterns",
    ]);
    let err = run_grounded_synthesis(
        &coord,
        &h,
        unconfirmed(),
        RecallFrameTuning::default(),
        NOW,
        &empty_names(),
        &[],
        Some(0), // zero cap: must be rejected
        None,
    )
    .expect_err("cap=0 must return an error, not succeed");

    assert_eq!(
        err,
        RecipeRunError::Recipe(RecipeError::InvalidCap { value: 0 }),
        "zero cap must raise RecipeError::InvalidCap(value: 0); got: {err}"
    );
}

// GS-7: a huge cap (usize::MAX) does not crash. The cap path handles values
// far beyond any realistic pool without overflow or panic. `.take(usize::MAX)`
// returns however many items exist.
#[test]
fn gs7_huge_cap_does_not_crash() {
    let (coord, h) = coord_with_rows(&[
        "solar flare event data",
        "coronal mass ejection impact",
    ]);
    let out = run_grounded_synthesis(
        &coord,
        &h,
        unconfirmed(),
        RecallFrameTuning::default(),
        NOW,
        &empty_names(),
        &[],
        Some(usize::MAX), // enormous cap: must not panic
        None,
    )
    .expect("huge cap must not crash");

    // usize::MAX does not truncate, so all recalled rows feed synthesis.
    assert_eq!(out.drawer_count, 2, "huge cap must not truncate a small pool");
}
