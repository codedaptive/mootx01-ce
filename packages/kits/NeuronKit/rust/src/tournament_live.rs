//! The live branch tournament (NEURONKIT_SPEC I-16, NK-TOUR-01 model).
//!
//! Benchmark a set of COW branches, disqualify any with silent migration
//! loss (C-13), rank the survivors, and surface an ADVISORY winner. Spec
//! invariant I-16: the tournament performs ZERO substrate writes and never
//! promotes. Its only substrate touch is the read-only `benchmark_live`,
//! which drives only `branch.recall_with(_, now)`.
//!
//! The ranking, gate, and tie-break logic is a PURE core (`rank_tournament`),
//! kept apart from the benchmark I/O. A single shared corpus yields a
//! non-disqualified report for at most one branch, because benchmark compares
//! corpus ids against per-branch minted drawer ids. Multi-branch ranking and
//! tie-break are therefore tested with fabricated `BenchmarkReport`s fed to
//! `rank_tournament`; the real wiring is tested end-to-end through
//! `run_tournament`.
//
// Over 150 lines: the inline tests, which stay in the module root so their test IDs hold.

mod disqualification_reason;
mod branch_score;
mod disqualified_branch;
mod tournament_report;
mod rank_tournament;
mod run_tournament;

pub use disqualification_reason::DisqualificationReason;
pub use branch_score::BranchScore;
pub use disqualified_branch::DisqualifiedBranch;
pub use tournament_report::TournamentReport;
pub use rank_tournament::rank_tournament;
pub use run_tournament::run_tournament;

#[cfg(test)]
use crate::benchmark_live::BenchmarkReport;

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    use genius_locus_kit::EstateCoordinator;
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::drawer_store::DrawerStore;
    use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
    use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
    use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
    use locus_kit::frames::CaptureFrame;

    const NOW: i64 = 1_700_000_000_000;

    /// Fabricate a benchmark report with deterministic inputs for `rank_tournament`.
    fn report(branch_id: &str, overlap: f32, mrr: f32, not_found: &[&str]) -> BenchmarkReport {
        BenchmarkReport {
            branch_id: branch_id.to_string(),
            query_count: 1,
            recall_overlap: overlap,
            recall_precision: overlap,
            mean_reciprocal_rank: mrr,
            not_found_in_branch: not_found.iter().map(|s| s.to_string()).collect(),
            new_in_branch: vec![],
            evaluated_at: NOW,
        }
    }

    // TR-1: survivors rank descending by combined = overlap * mrr; the top is
    // the advisory winner.
    #[test]
    fn tr1_ranks_descending_by_combined_score() {
        let scored = vec![
            ("low".to_string(), report("low", 0.5, 0.5, &[])), // 0.25
            ("high".to_string(), report("high", 1.0, 1.0, &[])), // 1.00
            ("mid".to_string(), report("mid", 0.8, 0.5, &[])), // 0.40
        ];
        let t = rank_tournament(scored, NOW);
        let order: Vec<&str> = t.ranking.iter().map(|b| b.branch_id.as_str()).collect();
        assert_eq!(order, vec!["high", "mid", "low"]);
        assert_eq!(t.winner.unwrap().branch_id, "high");
        assert!(t.disqualified.is_empty());
        assert_eq!(t.evaluated_at, NOW);
    }

    // TR-2: a branch with non-empty not_found is disqualified (C-13) — never
    // scored or ranked, retained with its reason.
    #[test]
    fn tr2_silent_loss_is_disqualified_before_ranking() {
        let scored = vec![
            ("clean".to_string(), report("clean", 1.0, 1.0, &[])),
            (
                "lossy".to_string(),
                report("lossy", 0.9, 0.9, &["missing-concept"]),
            ),
        ];
        let t = rank_tournament(scored, NOW);
        assert_eq!(t.ranking.len(), 1);
        assert_eq!(t.ranking[0].branch_id, "clean");
        assert_eq!(t.disqualified.len(), 1);
        assert_eq!(t.disqualified[0].branch_id, "lossy");
        assert_eq!(
            t.disqualified[0].reason,
            DisqualificationReason::SilentLoss { not_found_count: 1 }
        );
    }

    // TR-3: equal combined scores break by ascending branch-id string.
    #[test]
    fn tr3_ties_break_by_ascending_branch_id() {
        let scored = vec![
            ("zzz".to_string(), report("zzz", 0.8, 0.5, &[])), // 0.40
            ("aaa".to_string(), report("aaa", 0.5, 0.8, &[])), // 0.40
        ];
        let t = rank_tournament(scored, NOW);
        let order: Vec<&str> = t.ranking.iter().map(|b| b.branch_id.as_str()).collect();
        assert_eq!(order, vec!["aaa", "zzz"], "equal scores -> ascending id");
        assert_eq!(t.winner.unwrap().branch_id, "aaa");
    }

    // TR-4: empty input -> no winner, empty ranking/disqualified.
    #[test]
    fn tr4_empty_input_has_no_winner() {
        let t = rank_tournament(vec![], NOW);
        assert!(t.winner.is_none());
        assert!(t.ranking.is_empty());
        assert!(t.disqualified.is_empty());
    }

    // TR-5: end-to-end run_tournament over a real, clean branch — it is
    // benchmarked, survives the gate, and is the advisory winner.
    #[test]
    fn tr5_run_tournament_end_to_end() {
        // InMemoryDrawerStore::new allocates InMemoryStorage internally.
        let mut coord = EstateCoordinator::new();
        let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
        let h = coord
            .open(store, OwnerCredentials::new("owner"), 0, 100)
            .unwrap();
        let bid = coord.glk_derive_branch("b", &h, NOW).unwrap();

        let mut ids = Vec::new();
        for c in ["alpha", "beta"] {
            let frame = CaptureFrame::new(
                c,
                CaptureChannel::Typed,
                "study",
                LatticeAnchor::udc("0"),
                "alice",
                "test-v1",
            );
            ids.push(
                coord
                    .branch_handle_for(bid)
                    .unwrap()
                    .capture(frame, NOW)
                    .unwrap()
                    .id,
            );
        }

        let make_queries = || {
            let mk = || {
                let mut f = RecallFrame::new(vec![Filter::Unconfirmed]);
                f.hydration_level = HydrationLevel::Structured;
                f.ordering = Ordering::ByEventTimeDesc;
                f
            };
            vec![mk(), mk()]
        };

        let branch = coord.branch_handle_for(bid).unwrap();
        let t = run_tournament(std::slice::from_ref(branch), &ids, make_queries, NOW);
        assert!(
            t.disqualified.is_empty(),
            "clean branch is not disqualified"
        );
        assert_eq!(t.ranking.len(), 1);
        assert!(
            t.winner.is_some(),
            "the clean branch is the advisory winner"
        );
    }
}
