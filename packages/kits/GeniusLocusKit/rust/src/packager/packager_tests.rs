// codechi:test rit
// packager/packager_tests.rs — golden pins A..F3: the never fast path, the three
// gate verdicts, the cliff cutoff and the threshold defaults.
// Over 150 lines: the golden pins of the packager's fast path, gate verdicts, cliff cutoff and threshold defaults; the conversion splits a test file only past 300 lines.

use super::*;
use crate::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallResult, GLKRecallScoring,
    RecallFallbackPolicy, RecallHit, RecallOrigin, RecallPlan, RecallScoreVector,
    RecallWeights,
};
use crate::span_rerank::SpanRerankHit;
use locus_kit::drawer::Drawer;
use locus_kit::filter::RecallFrame;

const NOW_MS: i64 = 1_700_000_000_000_i64;

// Helper: build a minimal GLKRecallResult from hit specs.
//
// Each spec is (final_score, Option<(lexical_rank, span_cosine)>, content).
// When span evidence is provided a SpanRerankHit is attached with
// best_span_index/start/end zeroed (the packager reads only cosine and bm25_rank).
// union_profile is left None: m2 reads the span order, not signal_agreement.
// score.dense stays 0: m3 reads span cosines, not the dense-lane column.
fn make_result(
    hits_spec: &[(f32, Option<(usize, f32)>, &str)],
) -> GLKRecallResult {
    let hits: Vec<RecallHit> = hits_spec
        .iter()
        .enumerate()
        .map(|(i, (final_score, span_ev, content))| {
            let drawer = Drawer::new(
                format!("drawer-{}", i),
                *content,
                "test-room",
                "test-agent",
                NOW_MS,
                "test-model",
            );
            let span_hit = span_ev.map(|(bm25_rank, cosine)| SpanRerankHit {
                item_id: format!("hit-{}", i),
                best_span_index: 0,
                best_span_start: 0,
                best_span_end: 0,
                cosine,
                bm25_rank,
                content_version: String::new(),
            });
            RecallHit {
                id: format!("hit-{}", i),
                drawer: Some(drawer),
                sources: vec![],
                score: RecallScoreVector {
                    final_score: *final_score,
                    ..RecallScoreVector::ZERO
                },
                explanation: vec![],
                span_hit,
            }
        })
        .collect();

    let request = GLKRecallRequest::new(
        RecallFrame::new(vec![]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::MatrixAware,
        10,
        RecallFallbackPolicy::AllowDegraded,
        RecallOrigin::Internal,
    )
    .with_query_text("test query");

    let plan = RecallPlan {
        effective_mode: GLKRecallMode::UnionBest,
        frontier_k: 40,
        weights: RecallWeights::UNIFORM,
    };

    GLKRecallResult {
        request,
        plan,
        union_profile: None,
        hits,
        withheld_by_sensitivity: 0,
        dense_lane_status: None,
        degraded_stages: vec![],
        lane_ranks: std::collections::HashMap::new(),
        query_lattice_anchor: None,
        cross_encoder: None,
        route: None,
    }
}

// -----------------------------------------------------------------------
// A. answer:never fast path
// -----------------------------------------------------------------------

/// Golden pin A: answer:never returns all hits unchanged and no answer block.
#[test]
fn test_a_never_mode_fast_path() {
    let result = make_result(&[
        (0.90, None, "fruit banana information"),
        (0.30, None, "other content"),
    ]);
    let packager = GLKResultsPackager::new();
    let packaged = packager.package(&result, PackagerAnswerMode::Never, None, PackagerThresholds::default());

    assert_eq!(packaged.level, GLKResponseLevel::RowsOnly);
    assert!(packaged.answer_block.is_none());
    assert_eq!(packaged.rows.len(), 2, "never mode must return all hits");
    assert_eq!(packaged.total_count, 2);
}

// -----------------------------------------------------------------------
// B. CONFIDENT gate → L0AnswerOnly
// -----------------------------------------------------------------------

/// Golden pin B: CONFIDENT gate fires -> L0AnswerOnly (rows list empty).
///
/// Span evidence: h-0(cos=0.90,rank=1), h-1(cos=0.50,rank=2). Lexical and span
/// orders agree (0.90>0.50 => span leads same as lexical), footrule=0, m2=1.0>=t2.
/// m3=stddev(0.90,0.50)=0.20>=t3_prime. m1=(0.90-0.30)/0.90=0.67>=t1. m4=true.
#[test]
fn test_b_confident_gate_l0_answer_only() {
    let top_content = "fruit banana mango recall content test paragraph information";
    let result = make_result(&[
        (0.90, Some((1, 0.90)), top_content),
        (0.30, Some((2, 0.50)), "other content unrelated"),
    ]);
    let packager = GLKResultsPackager::new();
    let packaged = packager.package(
        &result,
        PackagerAnswerMode::Auto,
        Some("fruit banana information"),
        PackagerThresholds::default(),
    );

    assert_eq!(packaged.level, GLKResponseLevel::L0AnswerOnly, "CONFIDENT must produce L0AnswerOnly");
    assert!(packaged.answer_block.is_some(), "CONFIDENT must have answer block");
    assert_eq!(packaged.rows.len(), 0, "L0AnswerOnly must have empty rows");
    let block = packaged.answer_block.unwrap();
    assert_eq!(block.confidence_level, PackagerConfidenceLevel::Confident);
    assert!(block.signals.m1 >= 0.25, "m1={} must be ≥ t1=0.25", block.signals.m1);
    assert!(block.signals.m2 >= 0.50, "m2={} must be ≥ t2=0.50", block.signals.m2);
    assert!(block.signals.m4, "m4 must be true for CONFIDENT gate");
}

// -----------------------------------------------------------------------
// C. INTERMEDIATE gate → L1Full
// -----------------------------------------------------------------------

/// Golden pin C: INTERMEDIATE gate fires -> L1Full (answer block + rows).
///
/// Span evidence: lexical ranks [3,2,1] with cosines [0.80,0.50,0.30].
/// Lexical order (rank asc): [hit-2(rank1), hit-1(rank2), hit-0(rank3)].
/// Span order (cos desc): [hit-0(0.80), hit-1(0.50), hit-2(0.30)].
/// posS: {hit-0:0, hit-1:1, hit-2:2}. footrule = |0-2|+|1-1|+|2-0| = 4.
/// maximum = (3*3)/2 = 4. m2 = 1-4/4 = 0.0 < t2=0.50 -> not CONFIDENT.
/// m1=(0.70-0.40)/0.70=0.43>=t1'=0.05 (not WEAK from m1).
/// m3=stddev(0.80,0.50,0.30)=0.205>=t3_prime=0.10 (not WEAK from m3).
/// Neither CONFIDENT nor WEAK -> INTERMEDIATE.
#[test]
fn test_c_intermediate_gate_l1_full() {
    let result = make_result(&[
        (0.70, Some((3, 0.80)), "intermediate content first"),
        (0.40, Some((2, 0.50)), "intermediate content second"),
        (0.30, Some((1, 0.30)), "intermediate content third"),
    ]);
    let packager = GLKResultsPackager::new();
    let packaged = packager.package(
        &result,
        PackagerAnswerMode::Auto,
        Some("intermediate answer text"),
        PackagerThresholds::default(),
    );

    assert_eq!(packaged.level, GLKResponseLevel::L1Full, "INTERMEDIATE must produce L1Full");
    assert!(packaged.answer_block.is_some(), "INTERMEDIATE must have answer block");
    assert!(!packaged.rows.is_empty(), "L1Full must include rows");
    let block = packaged.answer_block.unwrap();
    assert_eq!(block.confidence_level, PackagerConfidenceLevel::Intermediate);
}

// -----------------------------------------------------------------------
// D. WEAK gate → RowsOnly
// -----------------------------------------------------------------------

/// Golden pin D: WEAK gate fires -> RowsOnly (no answer block).
///
/// Span evidence: cosines [0.80,0.50,0.20], ranks [1,2,3]. Lexical and span
/// orders agree, footrule=0, m2=1.0. m3=stddev(0.80,0.50,0.20)=0.245>=t3_prime.
/// m1=(0.520-0.500)/0.520=0.038<t1'=0.05 -> WEAK fires from m1 margin first.
#[test]
fn test_d_weak_gate_rows_only() {
    let result = make_result(&[
        (0.520, Some((1, 0.80)), "weak content first"),
        (0.500, Some((2, 0.50)), "weak content second"),
        (0.480, Some((3, 0.20)), "weak content third"),
    ]);
    let packager = GLKResultsPackager::new();
    let packaged = packager.package(
        &result,
        PackagerAnswerMode::Auto,
        Some("weak answer"),
        PackagerThresholds::default(),
    );

    assert_eq!(packaged.level, GLKResponseLevel::RowsOnly, "WEAK must produce RowsOnly");
    // Spec §5: WEAK carries no answer block — suppressed universally.
    assert!(packaged.answer_block.is_none(), "WEAK must produce no answer block (spec §5)");
}

// -----------------------------------------------------------------------
// E. Cliff cutoff fires at kMin
// -----------------------------------------------------------------------

/// Golden pin E: cliff fires at index kMin (3), cutoff = 4 rows returned.
///
/// Fixture: 7 hits with scores [0.90,0.85,0.80,0.75,0.20,0.18,0.16].
/// The large gap between hit[3]=0.75 and hit[4]=0.20 (gap=0.55) fires the cliff.
/// Spread over 7 scores = 0.90-0.16=0.74; threshold = 0.20*0.74=0.148.
/// i=3: gap = 0.80-0.75 = 0.05 < 0.148 (no cliff).
/// i=4: gap = 0.75-0.20 = 0.55 >= 0.148 -> fires -> cutoff=4.
///
/// Span evidence: hits 0-3 carry cosines [0.80,0.60,0.40,0.20], ranks [1,2,3,4].
/// Lexical and span orders agree, footrule=0, m2=1.0. m3=stddev>=0.10 (not WEAK).
/// m1=(0.90-0.85)/0.90=0.056>=t1'=0.05 (not WEAK from m1, < t1=0.25 not CONFIDENT).
/// m4=false (answer not in "cliff content 0"). -> INTERMEDIATE -> L1Full.
#[test]
fn test_e_cliff_cutoff_fires_at_kmin() {
    let result = make_result(&[
        (0.90, Some((1, 0.80)), "cliff content 0"),
        (0.85, Some((2, 0.60)), "cliff content 1"),
        (0.80, Some((3, 0.40)), "cliff content 2"),
        (0.75, Some((4, 0.20)), "cliff content 3"),
        (0.20, None, "cliff content 4"),
        (0.18, None, "cliff content 5"),
        (0.16, None, "cliff content 6"),
    ]);
    let packager = GLKResultsPackager::new();
    let packaged = packager.package(
        &result,
        PackagerAnswerMode::Always,
        Some("cliff test answer"),
        PackagerThresholds::default(),
    );

    // INTERMEDIATE -> L1Full (always mode: CONFIDENT -> L1Full too, but m4=false
    // and m1<t1 mean we cannot reach CONFIDENT here). The cliff fires at i=4.
    assert_eq!(packaged.level, GLKResponseLevel::L1Full, "always mode with INTERMEDIATE -> L1Full");
    assert_eq!(packaged.rows.len(), 4, "cliff must fire at i=4, returning 4 rows; got {}", packaged.rows.len());
}

// -----------------------------------------------------------------------
// F1. PackagerThresholds default values match spec
// -----------------------------------------------------------------------

#[test]
fn test_f1_thresholds_spec_defaults() {
    let t = PackagerThresholds::default();
    assert_eq!(t.t1, 0.25);
    assert_eq!(t.t2, 0.50);
    assert_eq!(t.t1_prime, 0.05);
    assert_eq!(t.t3_prime, 0.10);
    assert_eq!(t.c, 0.20);
    assert_eq!(t.k_min, 3);
    assert_eq!(t.k_max, 20);
}

// -----------------------------------------------------------------------
// F2. RecallTuningManifest packager_thresholds() round-trips through defaults
// -----------------------------------------------------------------------

#[test]
fn test_f2_recall_tuning_manifest_packager_thresholds_defaults() {
    let manifest = crate::coordinator::RecallTuningManifest::default();
    let t = manifest.packager_thresholds();
    assert_eq!(t.t1, 0.25);
    assert_eq!(t.t2, 0.50);
    assert_eq!(t.t1_prime, 0.05);
    assert_eq!(t.t3_prime, 0.10);
    assert_eq!(t.c, 0.20);
    assert_eq!(t.k_min, 3);
    assert_eq!(t.k_max, 20);
}

// -----------------------------------------------------------------------
// F3. PackagerAnswerMode::from_str parses all three values and rejects unknown
// -----------------------------------------------------------------------

#[test]
fn test_f3_packager_answer_mode_from_str() {
    assert_eq!(PackagerAnswerMode::from_str("never"), Some(PackagerAnswerMode::Never));
    assert_eq!(PackagerAnswerMode::from_str("always"), Some(PackagerAnswerMode::Always));
    assert_eq!(PackagerAnswerMode::from_str("auto"), Some(PackagerAnswerMode::Auto));
    assert_eq!(PackagerAnswerMode::from_str("maybe"), None);
    assert_eq!(PackagerAnswerMode::from_str(""), None);
}
