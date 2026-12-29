use std::collections::HashMap;

use genius_locus_kit::branches::BranchId;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};

/// A live `RecipeSubstrate` over a real `EstateCoordinator` + parent estate.
/// Branches are minted in the coordinator's registry. The estate-free `String`
/// branch ids the orchestration uses map back to the typed `BranchId` here.
pub struct LiveRecipeSubstrate<'a> {
    pub(super) coord: &'a mut EstateCoordinator,
    pub(super) parent: EstateHandle,
    pub(super) now: i64,
    /// estate-free branch id (the orchestration's `String`) -> typed BranchId.
    pub(super) branch_ids: HashMap<String, BranchId>,
    /// branch id -> plan name, for the `addedBy = "migration-{plan}"` field.
    pub(super) plan_names: HashMap<String, String>,
}

impl<'a> LiveRecipeSubstrate<'a> {
    /// Construct a live substrate that derives branches from `parent` in
    /// `coord`, capturing/benchmarking at the deterministic instant `now`, in epoch
    /// milliseconds. Every callee takes it unchanged: branch derivation, the branch
    /// capture (`filed_at`, `event_time`) and the benchmark recall.
    pub fn new(coord: &'a mut EstateCoordinator, parent: EstateHandle, now: i64) -> Self {
        Self {
            coord,
            parent,
            now,
            branch_ids: HashMap::new(),
            plan_names: HashMap::new(),
        }
    }

    /// Build a content-matched recall frame for a single corpus entry.
    /// Each frame carries `[Filter::Unconfirmed, Filter::ContentMatches(content)]`,
    /// so the benchmark query for entry `i` targets that entry's text. Without the
    /// content filter, every query returns the full unconfirmed set, and MRR falls
    /// toward a random-rank average instead of 1.0 on a clean migration.
    pub(super) fn content_query(content: &str) -> RecallFrame {
        let mut f = RecallFrame::new(vec![
            Filter::Unconfirmed,
            Filter::ContentMatches(content.to_string()),
        ]);
        f.hydration_level = HydrationLevel::Structured;
        f.ordering = Ordering::ByEventTimeDesc;
        f
    }
}
