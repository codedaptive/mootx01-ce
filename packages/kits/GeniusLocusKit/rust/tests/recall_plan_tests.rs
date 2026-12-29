// codechi:test rit
// recall_plan_tests.rs — the PLAN stage of the union-best recall
// (RECALL-PLAN-01): one cell test per formula, the question and no-question
// proposal sets, the named-scope scan, the encoder ablation key, the rerank
// directive, the developer-log plan, the by-door selector and its manifest
// word, the table algebra, the proposal mask and the fetch key's lexical
// depth. Pure: no estate is opened.
// Twin of Swift RecallFetchPlanTests.swift.

use std::collections::{BTreeMap, HashMap};

use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin};
use genius_locus_kit::recall_plan::{
    by_door_formula, CrossScope, BodyRows, PlanInputs, RecallFetchKey, RecallFetchPlan, RecallSignal,
    RecallTechnique, ReservedByDoorNibble, GRAPH_EXPANSION_TOTAL_CAP,
};
use genius_locus_kit::recall_ranker::{RecallFormula, RecallRows};
use genius_locus_kit::span_rerank::LEXICAL_DEPTH;
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use synapsekit::engine::metric::{DenseMetric, FloatMetric};

const K: usize = 64;

fn key(lexical_depth: usize) -> RecallFetchKey {
    let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
    frame.hydration_level = HydrationLevel::Full;
    let request = GLKRecallRequest::new(
        frame, GLKRecallMode::UnionBest, GLKRecallScoring::Raw, 10,
        RecallFallbackPolicy::AllowDegraded, RecallOrigin::Internal,
    ).with_query_text("q");
    RecallFetchKey::new([1; 16], &request, K, K, lexical_depth, DenseMetric::HAMMING, FloatMetric::Cosine)
}

/// A question over a fully wired estate: corpus, vector store, engram,
/// fingerprint and span encoder present; `Raw` scoring; a `Full` frame.
fn inputs(scoring: GLKRecallScoring) -> PlanInputs {
    PlanInputs {
        frontier_k: K, lexical_depth: LEXICAL_DEPTH, scoring, hydration: HydrationLevel::Full,
        shape_formula: None, shape_parameters: HashMap::new(), door: None, by_door: None,
        manifest_formula: None, manifest_parameters: HashMap::new(), developer_log: false, rerank_apply: false,
        corpus_present: true, vector_store_present: true, has_query_text: true,
        query_engram_present: true, query_fingerprint_present: true, scope_named: false,
        span_available: true, fetch_key: key(LEXICAL_DEPTH),
    }
}

/// Each formula's span, ratings and cross cells under `inputs(Raw)`.
fn expected(formula: RecallFormula) -> (bool, bool, CrossScope) {
    use RecallFormula::*;
    match formula {
        Weighted => (true, true, CrossScope::Off),
        Raw | Discriminative | Lexical => (false, false, CrossScope::Off),
        Rrf | LogBlend => (true, false, CrossScope::Off),
        // The cross column is on, and the cross pool orders rows by their
        // best lane rank, so span is filled pool-wide.
        RankConsensus | CrossRerank | LogAgreement | SoftOr | SoftAnd | Evidence => (true, false, CrossScope::BudgetSlice),
    }
}

#[test]
fn every_formulas_cells() {
    use RecallSignal::*;
    for formula in RecallFormula::ALL {
        let mut i = inputs(GLKRecallScoring::Raw);
        i.manifest_formula = Some(formula);
        let plan = RecallFetchPlan::make(&i);
        let (span, ratings, cross) = expected(formula);
        assert_eq!(plan.techniques.len(), 1);
        assert_eq!(plan.selected_technique().formula, formula);
        let n = &plan.needs;
        assert_eq!(n.propose.iter().copied().collect::<Vec<_>>(), vec![Bm25, Hamming, Dense, Fingerprint, Graph],
                   "{formula:?}: a question proposes from every query lane and the graph, never the frame scan");
        assert_eq!(n.depth[&Bm25], LEXICAL_DEPTH);
        assert_eq!(n.depth[&Dense], K);
        assert_eq!(n.depth[&Hamming], K);
        assert_eq!(n.depth[&Graph], GRAPH_EXPANSION_TOTAL_CAP);
        for column in [Bm25, Hamming, Dense, Matrix, GraphScore, Preference] {
            assert!(n.fill.contains(&column), "{formula:?}: {column:?} is filled for every row");
        }
        assert_eq!(n.fill.contains(&Span), span, "{formula:?}: span pool-wide");
        assert_eq!(n.fill.contains(&Ratings), ratings, "{formula:?}: ratings");
        assert_eq!(n.cross_scope, cross, "{formula:?}: cross scope");
        assert_eq!(n.fill.contains(&Cross), cross != CrossScope::Off);
        assert!(n.bodies.contains(BodyRows::TIE_ROWS) && n.bodies.contains(BodyRows::MMR_ROWS)
                && n.bodies.contains(BodyRows::RETURNED_ROWS));
        assert_eq!(n.bodies.contains(BodyRows::CROSS_ROWS), cross != CrossScope::Off);
        assert!(!n.fill.contains(&Locus) && !n.log);
        let want: BTreeMap<String, usize> = [("bm25", LEXICAL_DEPTH), ("hamming", K), ("dense", K),
            ("graph", GRAPH_EXPANSION_TOTAL_CAP)].into_iter().map(|(l, d)| (l.to_string(), d)).collect();
        assert_eq!(plan.selected_technique().propose_from.as_ref(), Some(&want));
    }
}

#[test]
fn lexical_depth_sets_bm25_proposal_depth() {
    let mut i = inputs(GLKRecallScoring::Raw);
    i.lexical_depth = 7;
    let plan = RecallFetchPlan::make(&i);
    assert_eq!(plan.needs.depth[&RecallSignal::Bm25], 7);
    assert_eq!(plan.selected_technique().propose_from.as_ref().unwrap()["bm25"], 7);
}

/// A fetch read at one lexical depth is not the fetch at another: keys that
/// differ only in the depth differ, so the fetch cache cannot serve one for
/// the other.
#[test]
fn fetch_key_carries_lexical_depth() {
    assert_ne!(key(7), key(LEXICAL_DEPTH));
    assert_eq!(key(7), key(7));
}

#[test]
fn without_a_question_the_frame_scan_proposes() {
    use RecallSignal::*;
    let mut i = inputs(GLKRecallScoring::Raw);
    i.has_query_text = false;
    i.query_engram_present = false;
    i.query_fingerprint_present = false;
    let n = RecallFetchPlan::make(&i).needs;
    assert_eq!(n.propose.iter().copied().collect::<Vec<_>>(), vec![Locus, Graph]);
    assert_eq!(n.depth[&Locus], K);
    assert!(!n.fill.contains(&Span));
}

#[test]
fn a_named_scope_runs_the_scan_without_proposing_from_it() {
    let mut i = inputs(GLKRecallScoring::Raw);
    i.scope_named = true;
    let n = RecallFetchPlan::make(&i).needs;
    assert!(n.fill.contains(&RecallSignal::Locus));
    assert!(!n.propose.contains(&RecallSignal::Locus));
}

#[test]
fn matrix_aware_fills_span_for_every_formula() {
    for formula in RecallFormula::ALL {
        let mut i = inputs(GLKRecallScoring::MatrixAware);
        i.manifest_formula = Some(formula);
        assert!(RecallFetchPlan::make(&i).needs.fill.contains(&RecallSignal::Span), "{formula:?}");
    }
}

#[test]
fn the_encoder_ablation_turns_span_off() {
    for formula in RecallFormula::ALL {
        let mut i = inputs(GLKRecallScoring::MatrixAware);
        i.manifest_formula = Some(formula);
        i.span_available = false;
        assert!(!RecallFetchPlan::make(&i).needs.fill.contains(&RecallSignal::Span), "{formula:?}");
    }
}

#[test]
fn a_rerank_directive_turns_the_cross_column_on() {
    let mut i = inputs(GLKRecallScoring::Raw);
    i.rerank_apply = true;
    let n = RecallFetchPlan::make(&i).needs;
    assert_eq!(n.cross_scope, CrossScope::BudgetSlice);
    assert!(n.bodies.contains(BodyRows::CROSS_ROWS));
    assert!(n.fill.contains(&RecallSignal::Span));
}

#[test]
fn the_developer_log_plans_every_formula() {
    use RecallSignal::*;
    let mut i = inputs(GLKRecallScoring::Raw);
    i.developer_log = true;
    i.manifest_formula = Some(RecallFormula::Lexical);
    let plan = RecallFetchPlan::make(&i);
    assert_eq!(plan.techniques.iter().map(|t| t.formula).collect::<Vec<_>>(), RecallFormula::ALL.to_vec());
    assert_eq!(plan.selected_technique().formula, RecallFormula::Lexical);
    assert_eq!(plan.needs.cross_scope, CrossScope::WholePool);
    for s in [Bm25, Hamming, Dense, Matrix, GraphScore, Preference, Span, Cross, Ratings, Bodies] {
        assert!(plan.needs.fill.contains(&s), "{s:?}");
    }
    assert!(plan.needs.log);
    let first = plan.techniques[0].propose_from.clone();
    assert!(plan.techniques.iter().all(|t| t.propose_from == first), "every technique proposes from the same lanes");
}

#[test]
fn door_index_thirteen_doors_recall_composed_at_twelve() {
    use genius_locus_kit::recall_plan::door_index;
    let doors = [
        "memory_search", "recall_shaped", "recall_precise", "recall_temporal", "recall_walk",
        "recall_connected", "recall_distilled", "recall_vague", "recall_similar", "recall_scoped",
        "memory_recall_transcript", "synthesize", "recall_composed",
    ];
    for (index, door) in doors.iter().enumerate() {
        assert_eq!(door_index(door), Some(index), "{door}");
    }
    assert_eq!(door_index("a_future_recipe"), None, "13 to 15 stay reserved");
    // The composed door reads its own nibble: 4 = Rrf at nibble 12.
    let mut i = inputs(GLKRecallScoring::Raw);
    i.by_door = Some(4 << (4 * 12));
    i.manifest_formula = Some(RecallFormula::Lexical);
    i.door = Some("recall_composed".into());
    assert_eq!(RecallFetchPlan::make(&i).selected_technique().formula, RecallFormula::Rrf);
    i.door = Some("synthesize".into());
    assert_eq!(RecallFetchPlan::make(&i).selected_technique().formula, RecallFormula::Lexical, "door 11's nibble is 0");
}

#[test]
fn by_door_selects_the_formula() {
    // recall_precise is door 2: nibble 4 = Rrf.
    let mut i = inputs(GLKRecallScoring::Raw);
    i.by_door = Some(4 << (4 * 2));
    i.door = Some("recall_precise".into());
    i.manifest_formula = Some(RecallFormula::Lexical);
    assert_eq!(RecallFetchPlan::make(&i).selected_technique().formula, RecallFormula::Rrf);
    i.door = Some("memory_search".into());
    assert_eq!(RecallFetchPlan::make(&i).selected_technique().formula, RecallFormula::Lexical, "nibble 0");
    i.door = None;
    assert_eq!(RecallFetchPlan::make(&i).selected_technique().formula, RecallFormula::Lexical, "no door");
    i.door = Some("a_future_recipe".into());
    assert_eq!(RecallFetchPlan::make(&i).selected_technique().formula, RecallFormula::Lexical, "unknown door");
    i.manifest_formula = None;
    i.door = Some("memory_search".into());
    assert_eq!(RecallFetchPlan::make(&i).selected_technique().formula, RecallFormula::Raw, "the Raw default");
    i.door = Some("recall_precise".into());
    i.shape_formula = Some(RecallFormula::LogBlend);
    assert_eq!(RecallFetchPlan::make(&i).selected_technique().formula, RecallFormula::LogBlend, "the Shape wins");
}

#[test]
fn by_door_nibble_values() {
    for (offset, formula) in RecallFormula::ALL.iter().enumerate() {
        assert_eq!(by_door_formula(offset as i64 + 1, 0), Ok(Some(*formula)));
    }
    assert_eq!(by_door_formula(0, 0), Ok(None));
    for reserved in 13u8..=15 {
        assert_eq!(by_door_formula((reserved as i64) << 12, 3),
                   Err(ReservedByDoorNibble { key: "recall_formula_by_door", door: 3, value: reserved }));
    }
    let top = 0xC000_0000_0000_0000u64 as i64;
    assert_eq!(by_door_formula(top, 15), Ok(Some(RecallFormula::Evidence)), "the top nibble reads through the sign bit");
}

#[test]
fn a_reserved_by_door_nibble_falls_through_and_records_the_stage() {
    let mut i = inputs(GLKRecallScoring::Raw);
    i.by_door = Some(14 << 4);
    i.door = Some("recall_shaped".into());
    i.manifest_formula = Some(RecallFormula::Lexical);
    let plan = RecallFetchPlan::make(&i);
    assert_eq!(plan.selected_technique().formula, RecallFormula::Lexical);
    assert_eq!(plan.degraded_stages, vec!["recall_formula_by_door".to_string()]);
}

#[test]
fn the_by_door_word_parses_decimal_and_hex() {
    use genius_locus_kit::recall_plan::parse_by_door_word as parse;
    assert_eq!(parse("1024"), Some(1024));
    assert_eq!(parse(" 0x400 "), Some(0x400));
    assert_eq!(parse("0xFFFFFFFFFFFFFFFF"), Some(-1));
    assert_eq!(parse("0x"), None);
    assert_eq!(parse("0x1FFFFFFFFFFFFFFFF"), None);
    assert_eq!(parse("rrf"), None);
}

#[test]
fn needs_union_and_minus() {
    use RecallSignal::*;
    let mut raw = inputs(GLKRecallScoring::Raw);
    raw.manifest_formula = Some(RecallFormula::Raw);
    let mut weighted = inputs(GLKRecallScoring::Raw);
    weighted.manifest_formula = Some(RecallFormula::Weighted);
    let a = RecallFetchPlan::make(&raw).needs;
    let b = RecallFetchPlan::make(&weighted).needs;
    let u = a.union(&b);
    assert!(u.fill.is_superset(&a.fill) && u.fill.is_superset(&b.fill));
    assert_eq!(b.minus(&a).fill.into_iter().collect::<Vec<_>>(), vec![Span, Ratings]);
    assert!(a.minus(&b).is_empty());
    assert!(u.minus(&u).is_empty());
}

#[test]
fn the_proposal_mask_admits_rows_ranked_within_depth() {
    let mut rows = RecallRows::new(vec!["a".into(), "b".into(), "c".into()]);
    rows.lane_rank.insert("bm25".into(), vec![1, 0, 9]);
    rows.lane_rank.insert("dense".into(), vec![0, 2, 0]);
    let lexical_only = RecallTechnique {
        formula: RecallFormula::Lexical, parameters: HashMap::new(),
        propose_from: Some([("bm25".to_string(), 5)].into_iter().collect()), needs: Default::default(),
    };
    assert!(lexical_only.proposes(0, &rows));
    assert!(!lexical_only.proposes(1, &rows));
    assert!(!lexical_only.proposes(2, &rows));
    let unmasked = RecallTechnique { propose_from: None, ..lexical_only };
    assert!((0..3).all(|i| unmasked.proposes(i, &rows)));
}
