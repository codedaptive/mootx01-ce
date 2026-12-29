// codechi:test zit
// Citation ids and the empty-answer containment rule, built from hand-made
// fixture hits rather than the shared golden-pin file.

use genius_locus_kit::packager::{
    GLKResultsPackager, PackagerAnswerMode, PackagerConfidenceLevel, PackagerThresholds,
};
use genius_locus_kit::recall::RecallHit;

use super::support::{make_hit, make_result, HitFixture};

// ---------------------------------------------------------------------------
// Citation ids and the empty-answer containment rule (Swift twin:
// `GLKResultsPackagerTests.citationsAreTheFirstFiveHydratedHits` and
// `autoWithNoAnswerTextNeverReachesConfident`)
// ---------------------------------------------------------------------------

/// Seven hits, two of them unhydrated (a tombstoned row the lane still
/// scored). The block's citation ids are the first five hits filtered to
/// the hydrated ones, exactly Swift `hits.prefix(5).compactMap { $0.drawer?.id }`.
///
/// Span evidence: lexical rank order matches span cosine order for all hits,
/// so footrule = 0, m2 = 1.0 >= t2. m3 = stddev of 5 cosines > t3_prime.
/// m1 = (0.90-0.30)/0.90 ≈ 0.67 >= t1. m4 = true. -> CONFIDENT.
#[test]
fn citations_are_the_first_five_hydrated_hits() {
    let content = "fruit banana mango recall content test paragraph information";
    // Top margin (0.90 -> 0.30) clears t1; the tail steps down by 0.05.
    // Span cosines decrease with rank so span order == lexical order (m2 = 1.0).
    let cosines = [0.90f32, 0.70, 0.60, 0.40, 0.30, 0.20, 0.10];
    let fixtures: Vec<HitFixture> = (0..7)
        .map(|i| {
            let score = if i == 0 { 0.90 } else { 0.30 - 0.05 * (i - 1) as f32 };
            HitFixture {
                id: format!("h-{i}"),
                final_score: score,
                span_cosine: Some(cosines[i]),
                lexical_rank: Some(i + 1),
                drawer_content: if i == 1 || i == 3 { None } else { Some(content.to_string()) },
            }
        })
        .collect();
    let hits: Vec<RecallHit> = fixtures.iter().map(make_hit).collect();
    let result = make_result(hits);
    let packaged = GLKResultsPackager::new().package(
        &result,
        PackagerAnswerMode::Auto,
        Some("fruit banana information"),
        PackagerThresholds::default(),
    );
    let block = packaged.answer_block.expect("CONFIDENT fixture carries a block");
    assert_eq!(block.confidence_level, PackagerConfidenceLevel::Confident);
    assert_eq!(block.citation_ids, vec!["h-0", "h-2", "h-4"]);
}

/// With no composed answer the containment signal is undefined and reads
/// false (Swift's guard), so the gate can reach INTERMEDIATE but never
/// CONFIDENT, whatever the margins say. The Rust product path passes no
/// answer, which is why this rule decides its ceiling.
///
/// Span evidence: h-0(cos=0.90,rank=1), h-1(cos=0.50,rank=2). Lexical and span
/// orders agree, footrule=0, m2=1.0>=t2. m3=stddev(0.90,0.50)=0.20>=t3_prime.
/// m1=(0.90-0.30)/0.90=0.67>=t1. With answer: m4=true->CONFIDENT.
/// Without answer: m4=false->INTERMEDIATE.
#[test]
fn auto_with_no_answer_text_never_reaches_confident() {
    let content = "fruit banana mango recall content test paragraph information";
    let fixtures = [
        HitFixture {
            id: "h-0".into(),
            final_score: 0.90,
            span_cosine: Some(0.90),
            lexical_rank: Some(1),
            drawer_content: Some(content.into()),
        },
        HitFixture {
            id: "h-1".into(),
            final_score: 0.30,
            span_cosine: Some(0.50),
            lexical_rank: Some(2),
            drawer_content: Some(content.into()),
        },
    ];
    let hits: Vec<RecallHit> = fixtures.iter().map(make_hit).collect();
    let result = make_result(hits);
    let packager = GLKResultsPackager::new();
    let with_answer = packager.package(
        &result,
        PackagerAnswerMode::Auto,
        Some("fruit banana information"),
        PackagerThresholds::default(),
    );
    assert_eq!(
        with_answer.answer_block.as_ref().map(|b| b.confidence_level),
        Some(PackagerConfidenceLevel::Confident),
        "control: the same hits reach CONFIDENT with a contained answer"
    );
    let without = packager.package(&result, PackagerAnswerMode::Auto, None, PackagerThresholds::default());
    let block = without.answer_block.expect("INTERMEDIATE still carries the block");
    assert!(!block.signals.m4, "m4 must read false with no answer text");
    assert_eq!(block.confidence_level, PackagerConfidenceLevel::Intermediate);
}
