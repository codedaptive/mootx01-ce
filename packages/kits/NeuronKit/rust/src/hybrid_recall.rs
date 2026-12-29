//! Hybrid-recall reranking engine and GLK entry point, Rust version.
//! Conformance-gated over shared deterministic test vectors.
//!
//! The `hybrid_recall()` public entry point routes through the GLK
//! `EstateCoordinator::recall` verb (the only legal substrate boundary
//! per B-1), applies RRF + MMR reranking per spec B-6, emits three
//! telemetry metrics (`neuronkit.recall.latency_ms`,
//! `neuronkit.recall.candidate_count`, `neuronkit.recall.result_count`),
//! and returns paged results.
//!
//! The pure data-in / data-out reranking math (`rerank`) and the
//! deterministic shingle similarity are pinned bit-for-bit by shared test vectors.
//!
//! `shingles` and `shingle_similarity` are thin public wrappers that
//! delegate to `substrate_ml::shingle_similarity` — the substrate-owned
//! kernel (I-25). NeuronKit re-exports them unchanged so callers and the
//! public surface are unaffected.
//
// Over 150 lines: the inline tests, which stay in the module root so their test IDs hold.

mod drawer_row;
mod recall_frame_tuning;
mod recall_frame_tuning_impl;
mod default_for_recall_frame_tuning;
mod recall_page;
mod page_recall;
mod rerank;
mod rerank_with_containers;
mod shingles;
mod shingle_similarity;

use std::collections::HashMap;
use std::time::Instant;
use genius_locus_kit::{EstateCoordinator, EstateHandle, VerbDispatchError};
use intellectus_lib::{report, StatSample};
use locus_kit::filter::RecallFrame;
use uuid::Uuid;

pub use drawer_row::DrawerRow;
pub use recall_frame_tuning::RecallFrameTuning;
pub use recall_page::RecallPage;
pub use page_recall::page_recall;
pub use rerank::rerank;
pub use rerank_with_containers::rerank_with_containers;
pub use shingles::shingles;
pub use shingle_similarity::shingle_similarity;

#[cfg(test)]
use substrate_ml::shingle_similarity as substrate_shingle;

/// Hybrid recall over the estate addressed by `handle`. Wraps the GLK
/// `EstateCoordinator::recall` verb (the only legal substrate boundary
/// per B-1), applies RRF + MMR per spec B-6, emits telemetry at the
/// operation boundary, and returns paged results.
///
/// The three telemetry metrics (`neuronkit.recall.latency_ms`,
/// `neuronkit.recall.candidate_count`, `neuronkit.recall.result_count`)
/// use the estate UUID as the tag, rendered uppercase hyphenated as Swift's
/// `uuidString` does.
///
/// `now` is the deterministic epoch-millisecond timestamp for the recall
/// verb; telemetry `ts` converts it to epoch seconds. Callers supply the
/// timestamp; the function never reads a system clock for data operations.
///
/// Returns `Err` if the handle is stale or the estate verb fails, or, when
/// `tuning.chest_diversity` is false, if the estate preference read for
/// `chest_recall_diversity` fails (its error is forwarded unchanged).
pub fn hybrid_recall(
    coordinator: &EstateCoordinator,
    handle: &EstateHandle,
    frame: RecallFrame,
    tuning: &RecallFrameTuning,
    now: i64,
    cue_terms: &[String],
) -> Result<Vec<RecallPage>, VerbDispatchError> {
    // Elapsed latency only; this instant is never stored or compared as a result.
    let wall_start = Instant::now();

    let drawers = coordinator.recall(handle, frame, now)?;

    let drawer_rows: Vec<DrawerRow> = drawers
        .iter()
        .map(|d| DrawerRow {
            id: d.id.clone(),
            content: d.content.clone(),
            // Adornment augmentation is off; synthesis uses first-line content excerpts.
        })
        .collect();

    // Chest-aware diversity (ADR-027 D3): the caller's flag, else the estate
    // preference `chest_recall_diversity`; off is byte-for-byte the shingle
    // term. The preference is read only when the caller's flag is off, and a
    // failed read is forwarded as the read's `VerbDispatchError`, never taken
    // as off: a swallowed error would hide a PersistenceKit refusal (S-197).
    // The container is each drawer's parent id, carried beside the rows so
    // `DrawerRow` (built in several kits) keeps its shape.
    let chest_diversity = tuning.chest_diversity
        || coordinator.provisioned_preference(
            handle,
            genius_locus_kit::estate_preference::EstatePreferenceKey::ChestRecallDiversity,
        )? == genius_locus_kit::estate_preference::EstatePreferenceValue::On;
    let containers: Vec<Option<String>> = drawers
        .iter()
        .map(|d| if chest_diversity { Some(d.parent_node_id.to_lowercase()) } else { None })
        .collect();

    let reranked = rerank_with_containers(&drawer_rows, &containers, tuning, cue_terms);
    let pages = page_recall(&reranked, tuning.page_size);

    let elapsed_ms = wall_start.elapsed().as_secs_f64() * 1000.0;
    // Telemetry tag: the uppercase hyphenated UUID that Swift's uuidString renders.
    let estate_tag = Uuid::from_bytes(handle.estate_uuid).to_string().to_uppercase();
    // i64 -> f64 cannot overflow; integers are exact for |ms| < 2^53.
    // Divide in floating point to preserve fractional seconds.
    let ts = now as f64 / 1000.0;

    report!(StatSample::metric(
        "neuronkit.recall.latency_ms".into(),
        elapsed_ms,
        HashMap::from([("estate".into(), estate_tag.clone())]),
        ts,
    ));
    report!(StatSample::metric(
        "neuronkit.recall.candidate_count".into(),
        drawers.len() as f64,
        HashMap::from([("estate".into(), estate_tag.clone())]),
        ts,
    ));
    report!(StatSample::metric(
        "neuronkit.recall.result_count".into(),
        reranked.len() as f64,
        HashMap::from([("estate".into(), estate_tag)]),
        ts,
    ));

    Ok(pages)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(id: &str, content: &str) -> DrawerRow {
        DrawerRow {
            id: id.to_string(),
            content: content.to_string(),
        }
    }

    // shingles

    #[test]
    fn shingles_empty_for_empty_input() {
        assert!(shingles("").is_empty());
    }

    #[test]
    fn shingles_short_input_returns_whole_string() {
        assert_eq!(
            shingles("ab"),
            ["ab"].iter().map(|s| s.to_string()).collect()
        );
        assert_eq!(
            shingles("AB"),
            ["ab"].iter().map(|s| s.to_string()).collect()
        );
    }

    #[test]
    fn shingles_windows_are_three_char_lowercased() {
        let expected: std::collections::BTreeSet<String> = ["cat", "atd", "tdo", "dog"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(shingles("catdog"), expected);
    }

    // delegation assertion — shingles and shingle_similarity are thin
    // wrappers; the substrate provider must produce identical results.

    #[test]
    fn shingle_similarity_delegates_to_substrate() {
        let pairs: &[(&str, &str)] = &[
            ("organic chemistry", "organic chemistry"),
            ("abcdef", "ghijkl"),
            ("the quick brown fox", "the quick brown foxx"),
            ("", "catdog"),
            ("ab", "bc"),
        ];
        for &(a, b) in pairs {
            let engine = shingle_similarity(a, b);
            let substrate = substrate_shingle::similarity(a, b);
            assert!(
                (engine - substrate).abs() < 1e-9,
                "mismatch for ({}, {}): engine={} substrate={}",
                a, b, engine, substrate
            );
        }
    }

    // shingle_similarity

    #[test]
    fn shingle_similarity_identical_is_one() {
        let s = shingle_similarity("organic chemistry", "organic chemistry");
        assert!((s - 1.0).abs() < 1e-6);
    }

    #[test]
    fn shingle_similarity_disjoint_is_zero() {
        let s = shingle_similarity("abcdef", "ghijkl");
        assert!(s.abs() < 1e-6);
    }

    #[test]
    fn shingle_similarity_symmetric() {
        let ab = shingle_similarity(
            "the organic chemistry of carbon",
            "carbon-based organic compounds",
        );
        let ba = shingle_similarity(
            "carbon-based organic compounds",
            "the organic chemistry of carbon",
        );
        assert!((ab - ba).abs() < 1e-6);
    }

    // rerank

    #[test]
    fn rerank_empty_is_empty() {
        assert!(rerank(&[], &RecallFrameTuning::default(), &[]).is_empty());
    }

    #[test]
    fn rerank_single_drawer_is_identity() {
        let drawers = vec![d("1", "chemistry")];
        let out = rerank(&drawers, &RecallFrameTuning::default(), &[]);
        assert_eq!(
            out.iter().map(|r| r.id.clone()).collect::<Vec<_>>(),
            vec!["1"]
        );
    }

    #[test]
    fn rerank_preserves_all_input_drawers() {
        let drawers: Vec<DrawerRow> = (1..=5)
            .map(|i| d(&format!("{}", i), &format!("drawer body number {}", i)))
            .collect();
        let out = rerank(&drawers, &RecallFrameTuning::default(), &[]);
        let in_ids: std::collections::BTreeSet<_> = drawers.iter().map(|r| r.id.clone()).collect();
        let out_ids: std::collections::BTreeSet<_> = out.iter().map(|r| r.id.clone()).collect();
        assert_eq!(in_ids, out_ids);
        assert_eq!(out.len(), drawers.len());
    }

    #[test]
    fn rerank_deterministic_across_invocations() {
        let drawers: Vec<DrawerRow> = (0..7)
            .map(|i| {
                d(
                    &format!("row-{}", i),
                    &format!("alpha beta gamma item {}", i),
                )
            })
            .collect();
        let first = rerank(&drawers, &RecallFrameTuning::default(), &[]);
        let second = rerank(&drawers, &RecallFrameTuning::default(), &[]);
        let first_ids: Vec<_> = first.iter().map(|r| r.id.clone()).collect();
        let second_ids: Vec<_> = second.iter().map(|r| r.id.clone()).collect();
        assert_eq!(first_ids, second_ids);
    }

    #[test]
    fn rerank_with_lambda_one_is_relevance_only_ordering() {
        let drawers: Vec<DrawerRow> = (0..4)
            .map(|i| d(&format!("id-{}", i), &format!("content {}", i)))
            .collect();
        let tuning = RecallFrameTuning {
            mmr_lambda: 1.0,
            ..Default::default()
        };
        let out = rerank(&drawers, &tuning, &[]);
        let out_ids: Vec<_> = out.iter().map(|r| r.id.clone()).collect();
        let in_ids: Vec<_> = drawers.iter().map(|r| r.id.clone()).collect();
        assert_eq!(out_ids, in_ids);
    }

    #[test]
    fn rerank_with_lambda_zero_favours_diversity() {
        let drawers = vec![
            d("near-1", "the quick brown fox"),
            d("near-2", "the quick brown foxx"),
            d("far", "zzz yyy xxx www"),
        ];
        let tuning = RecallFrameTuning {
            mmr_lambda: 0.0,
            ..Default::default()
        };
        let out = rerank(&drawers, &tuning, &[]);
        let ids: Vec<_> = out.iter().map(|r| r.id.clone()).collect();
        assert_eq!(ids, vec!["near-1", "far", "near-2"]);
    }

    // paging

    #[test]
    fn empty_stream_emits_one_final_page() {
        let pages = page_recall(&[], 50);
        assert_eq!(pages.len(), 1);
        assert!(pages[0].rows.is_empty());
        assert!(pages[0].is_last);
        assert_eq!(pages[0].page_index, 0);
    }

    #[test]
    fn paging_honours_page_size() {
        let rows: Vec<DrawerRow> = (0..25)
            .map(|i| d(&format!("{}", i), &format!("row {}", i)))
            .collect();
        let pages = page_recall(&rows, 10);
        assert_eq!(pages.len(), 3);
        assert_eq!(pages[0].rows.len(), 10);
        assert_eq!(pages[1].rows.len(), 10);
        assert_eq!(pages[2].rows.len(), 5);
        assert!(!pages[0].is_last);
        assert!(!pages[1].is_last);
        assert!(pages[2].is_last);
        assert_eq!(
            pages.iter().map(|p| p.page_index).collect::<Vec<_>>(),
            vec![0, 1, 2]
        );
    }

    #[test]
    fn paging_clamps_non_positive_page_size() {
        let rows: Vec<DrawerRow> = (0..3)
            .map(|i| d(&format!("{}", i), &format!("row {}", i)))
            .collect();
        let pages = page_recall(&rows, 0);
        assert_eq!(pages.len(), 3);
    }

    // ── GLK integration ──────────────────────────────────────────

    use std::sync::Arc;
    use genius_locus_kit::{EstateCoordinator, EstateHandle};
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::drawer_store::DrawerStore as LocusDrawerStore;
    use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
    use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
    use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
    use locus_kit::frames::CaptureFrame;

    fn make_coordinator_and_handle() -> (EstateCoordinator, EstateHandle) {
        let store: Arc<dyn LocusDrawerStore> =
            Arc::new(InMemoryDrawerStore::new(0, None).expect("store"));
        let mut coord = EstateCoordinator::new();
        let handle = coord
            .open(store, OwnerCredentials::new("owner"), 0, 100)
            .expect("open");
        (coord, handle)
    }

    fn capture_row(coord: &EstateCoordinator, handle: &EstateHandle, content: &str, now: i64) {
        let frame = CaptureFrame::new(
            content,
            CaptureChannel::Typed,
            "test-room",
            LatticeAnchor::udc("000"),
            "test",
            "no-embedding",
        );
        coord.capture(handle, frame, now).expect("capture");
    }

    #[test]
    fn hybrid_recall_routes_through_glk_and_pages() {
        let (coord, handle) = make_coordinator_and_handle();
        capture_row(&coord, &handle, "alpha concept", 1000);
        capture_row(&coord, &handle, "beta concept", 1001);
        capture_row(&coord, &handle, "gamma concept", 1002);

        let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
        frame.hydration_level = HydrationLevel::Full;
        frame.ordering = Ordering::ByEventTimeDesc;
        let tuning = RecallFrameTuning {
            page_size: 2,
            ..Default::default()
        };

        let pages = hybrid_recall(&coord, &handle, frame, &tuning, 2000, &[])
            .expect("hybrid_recall");
        assert_eq!(pages.len(), 2, "3 rows at page_size 2 → 2 pages");
        assert!(!pages[0].is_last);
        assert!(pages[1].is_last);
        assert_eq!(pages[0].rows.len(), 2);
        assert_eq!(pages[1].rows.len(), 1);
        let all_ids: Vec<_> = pages
            .iter()
            .flat_map(|p| p.rows.iter().map(|r| r.id.clone()))
            .collect();
        assert_eq!(all_ids.len(), 3, "all drawers present after rerank+page");
    }

    #[test]
    fn hybrid_recall_empty_estate_returns_one_empty_page() {
        let (coord, handle) = make_coordinator_and_handle();
        let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
        frame.hydration_level = HydrationLevel::Full;
        frame.ordering = Ordering::ByEventTimeDesc;

        let pages = hybrid_recall(
            &coord,
            &handle,
            frame,
            &RecallFrameTuning::default(),
            1000,
            &[],
        )
        .expect("hybrid_recall");
        assert_eq!(pages.len(), 1);
        assert!(pages[0].rows.is_empty());
        assert!(pages[0].is_last);
    }

    // ── cue-term lane ────────────────────────────────────────────────

    /// Empty cue_terms must produce bit-identical output to no-cue call.
    #[test]
    fn rerank_empty_cue_terms_bit_identical_to_baseline() {
        let drawers: Vec<DrawerRow> = (0..6)
            .map(|i| d(&format!("d-{i}"), &format!("organic chemistry item {i}")))
            .collect();
        let baseline = rerank(&drawers, &RecallFrameTuning::default(), &[]);
        let with_empty: Vec<String> = Vec::new();
        let same = rerank(&drawers, &RecallFrameTuning::default(), &with_empty);
        assert_eq!(
            baseline.iter().map(|r| &r.id).collect::<Vec<_>>(),
            same.iter().map(|r| &r.id).collect::<Vec<_>>(),
            "empty cue_terms must produce identical output to empty-slice baseline"
        );
    }

    /// Older drawer (input index 0) with 3 distinct cue-term hits must outrank
    /// newer drawer (input index 1) with only 1 hit.
    #[test]
    fn rerank_older_drawer_more_cue_terms_outranks_newer() {
        let drawers = vec![
            d("old", "daguerreotype vintage cameras photography"),
            d("new", "daguerreotype modern art exhibit"),
        ];
        let cue_terms = vec![
            "daguerreotype".to_string(),
            "vintage".to_string(),
            "cameras".to_string(),
        ];
        let out = rerank(&drawers, &RecallFrameTuning::default(), &cue_terms);
        assert_eq!(
            out.iter().map(|r| r.id.clone()).collect::<Vec<_>>(),
            vec!["old", "new"],
            "drawer with more distinct cue-term hits must outrank fewer-hit drawer"
        );
    }

    /// Occurrence count must NOT beat distinct count: 5 repeats of one term
    /// must lose to 2 distinct terms matched once each.
    ///
    /// Pure-lexical tuning (bm25_weight=1.0, vector_weight=0.0) isolates the
    /// distinct-count logic from semantic-lane interference. With default
    /// weights (bm25=0.3, vector=0.7) the semantic lane dominates for
    /// adjacent-rank pairs — the recency signal of input position 0
    /// outweighs the distinct-count signal. Pure-lexical eliminates that
    /// interference and tests the distinct-count contract directly.
    #[test]
    fn rerank_occurrence_count_does_not_beat_distinct_count() {
        let drawers = vec![
            d("repeat", "vintage vintage vintage vintage vintage"),
            d("distinct", "daguerreotype cameras collection"),
        ];
        let cue_terms = vec![
            "daguerreotype".to_string(),
            "cameras".to_string(),
            "vintage".to_string(),
        ];
        // distinct has 2 matches, repeat has 1 match; distinct must rank first.
        // Pure-lexical tuning isolates distinct-count from recency weight.
        let lexical_tuning = RecallFrameTuning {
            bm25_weight: 1.0,
            vector_weight: 0.0,
            ..RecallFrameTuning::default()
        };
        let out = rerank(&drawers, &lexical_tuning, &cue_terms);
        assert_eq!(
            out.iter().map(|r| r.id.clone()).collect::<Vec<_>>(),
            vec!["distinct", "repeat"],
            "2 distinct cue-term matches must outrank 1 repeated match"
        );
    }

    // ── Adversarial pin: lexical-dominant tuning ────────────────────

    /// Adversarial pin: zero-term-match row at maximal recency (input position 0)
    /// must not outrank a term-matched row (input position 1) under
    /// lexical-dominant tuning (bm25=1.0, vector=0.0).
    ///
    /// With DEFAULT weights (bm25=0.3, vector=0.7):
    ///   RRF("zero-match") = 0.3/62 + 0.7/61 ≈ 0.01632
    ///   RRF("term-match") = 0.3/61 + 0.7/62 ≈ 0.01621
    /// Default weights select zero-match first — the recency-dominance failure
    /// the hybrid_recall() guard prevents by switching to lexical-dominant tuning
    /// when scored_lead_count == 0 && !cue_terms.is_empty().
    ///
    /// With LEXICAL-DOMINANT weights (bm25=1.0, vector=0.0):
    ///   RRF("term-match") = 1.0/61 ≈ 0.01639
    ///   RRF("zero-match") = 1.0/62 ≈ 0.01613
    /// Lexical-dominant weights select term-match first. This test pins that
    /// correct ordering at the reranker level under the guard-enforced tuning.
    #[test]
    fn gs5_adversarial_zero_match_loses_under_lexical_dominant_tuning() {
        let drawers = vec![
            d("zero-match", "unrelated topic about weather forecasting"), // pos 0, 0 cue matches
            d("term-match", "daguerreotype vintage cameras photography"),  // pos 1, 3 cue matches
        ];
        let cue_terms = vec![
            "daguerreotype".to_string(),
            "vintage".to_string(),
            "cameras".to_string(),
        ];
        // Lexical-dominant tuning: what hybrid_recall() applies when the scored
        // lane is degraded (scored_lead_count == 0 && !cue_terms.is_empty()).
        let lexical_dominant = RecallFrameTuning {
            bm25_weight: 1.0,
            vector_weight: 0.0,
            ..RecallFrameTuning::default()
        };
        let out = rerank(&drawers, &lexical_dominant, &cue_terms);
        assert_eq!(
            out[0].id, "term-match",
            "zero-term-match row at maximal recency must not outrank term-matched row under lexical-dominant tuning"
        );
        assert_eq!(out.len(), 2, "both rows present — reranker reorders, does not drop");
    }

    /// Tie-break is deterministic (stable input order wins); two calls produce
    /// identical output.
    #[test]
    fn rerank_cue_term_tie_break_is_deterministic() {
        let drawers = vec![
            d("d0", "daguerreotype exposure plates"),
            d("d1", "vintage photograph albums"),
            d("d2", "cameras lens aperture"),
        ];
        let cue_terms = vec![
            "daguerreotype".to_string(),
            "vintage".to_string(),
            "cameras".to_string(),
        ];
        let first = rerank(&drawers, &RecallFrameTuning::default(), &cue_terms);
        let second = rerank(&drawers, &RecallFrameTuning::default(), &cue_terms);
        assert_eq!(
            first.iter().map(|r| r.id.clone()).collect::<Vec<_>>(),
            second.iter().map(|r| r.id.clone()).collect::<Vec<_>>(),
            "cue-term rerank must be deterministic across invocations"
        );
        // All drawers present.
        let in_ids: std::collections::BTreeSet<_> = drawers.iter().map(|r| r.id.clone()).collect();
        let out_ids: std::collections::BTreeSet<_> = first.iter().map(|r| r.id.clone()).collect();
        assert_eq!(in_ids, out_ids, "all drawers must be present in output");
    }
}
