//! The live migration recall-fidelity benchmark (NEURONKIT_SPEC B-7).
//!
//! It scores how faithfully a COW branch recalls the concepts of an origin
//! corpus. The ONLY substrate call it makes is `branch.recall_with(frame, now)`
//! per query — read-only, the C-13 corollary; the branch is never
//! perturbed. Every metric is delegated to the conformance-gated
//! `benchmark_scoring::score` (already in this crate), so this module is a thin,
//! faithful orchestration over the branch surface and the scoring core.
//!
//! Callers build one query frame per corpus entry; this takes the expected ids
//! and the query frames directly, which is exactly the data
//! `benchmark_scoring::score` depends on. `branch_id` and `evaluated_at`
//! are the only branch-/clock-supplied fields.

mod benchmark_report;
mod benchmark;

pub use benchmark_report::BenchmarkReport;
pub use benchmark::benchmark;

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    use genius_locus_kit::branches::BranchId;
    use genius_locus_kit::{EstateCoordinator, EstateHandle};
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::drawer_store::DrawerStore;
    use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
    use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
    use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
    use locus_kit::frames::CaptureFrame;

    const NOW: i64 = 1_700_000_000_000;

    /// Open an empty parent estate in a coordinator and derive a branch from
    /// it (branches are minted by the kit's verb). Returns
    /// the coordinator (owning the branch) and the branch id.
    fn empty_branch() -> (EstateCoordinator, EstateHandle, BranchId) {
        let mut coord = EstateCoordinator::new();
        // InMemoryDrawerStore::new allocates InMemoryStorage internally.
        let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
        let h = coord
            .open(store, OwnerCredentials::new("owner"), 0, 100)
            .unwrap();
        let bid = coord.glk_derive_branch("b", &h, NOW).unwrap();
        (coord, h, bid)
    }

    fn cap(coord: &EstateCoordinator, bid: BranchId, content: &str) -> String {
        let frame = CaptureFrame::new(
            content,
            CaptureChannel::Typed,
            "study",
            LatticeAnchor::udc("0"),
            "alice",
            "test-v1",
        );
        coord
            .branch_handle_for(bid)
            .unwrap()
            .capture(frame, NOW)
            .unwrap()
            .id
    }

    /// A per-query recall frame over the branch's unconfirmed rows (freshly
    /// captured rows are unconfirmed, so the filter must admit them — the
    /// same `Filter::Unconfirmed` the branch's own snapshot recall uses).
    /// One frame per corpus concept; the set metrics use the union of all
    /// queries' results, so this is sufficient to exercise the branch-recall
    /// plumbing while the scoring math itself is gated by benchmark_scoring.
    fn query() -> RecallFrame {
        let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
        frame.hydration_level = HydrationLevel::Structured;
        frame.ordering = Ordering::ByEventTimeDesc;
        frame
    }

    // BL-1: perfect recall — every corpus concept is found in its own query,
    // nothing is lost. recallOverlap = 1, notFound empty (C-13 clean).
    #[test]
    fn bl1_perfect_recall_is_clean() {
        let (coord, _h, bid) = empty_branch();
        let id_a = cap(&coord, bid, "alpha concept");
        let id_b = cap(&coord, bid, "beta concept");
        let expected = vec![id_a.clone(), id_b.clone()];
        let queries = vec![query(), query()];

        let branch = coord.branch_handle_for(bid).unwrap();
        let report = benchmark(branch, &expected, queries, NOW);
        assert_eq!(report.query_count, 2);
        assert!(report.not_found_in_branch.is_empty(), "C-13: nothing lost");
        assert_eq!(report.recall_overlap, 1.0, "found set == expected set");
        assert_eq!(report.evaluated_at, NOW);
        assert!(!report.branch_id.is_empty());
    }

    // BL-2: silent loss — a corpus concept whose row was never captured into
    // the branch surfaces in not_found_in_branch (the C-13 disqualifier).
    #[test]
    fn bl2_silent_loss_is_flagged() {
        let (coord, _h, bid) = empty_branch();
        let id_a = cap(&coord, bid, "alpha concept");
        // expected includes a ghost id that was never captured.
        let ghost = "concept-never-migrated".to_string();
        let expected = vec![id_a, ghost.clone()];
        // One query that finds alpha; the ghost has no row to find.
        let queries = vec![query(), query()];

        let branch = coord.branch_handle_for(bid).unwrap();
        let report = benchmark(branch, &expected, queries, NOW);
        assert!(
            report.not_found_in_branch.contains(&ghost),
            "the un-migrated concept is the C-13 loss signal: {:?}",
            report.not_found_in_branch
        );
    }
}
