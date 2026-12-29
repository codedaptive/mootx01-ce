// estate_branch_row_reads.rs — EstateBranch's whole-estate row scans and the
// wing/room name lookup the row copies use.

use std::sync::Arc;

use locus_kit::drawer::Drawer;
use locus_kit::estate::Estate;
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use uuid::Uuid;

use super::EstateBranch;

impl EstateBranch {
    /// Recall every unconfirmed row from an estate at `.structured` hydration,
    /// draining all pages. Used by the ID-only scans (`recall`,
    /// `compare_to_parent`) where the content body is not needed — `.structured`
    /// returns `content = ""` per spec § 7.3, which is correct for ID diffing.
    pub(super) fn recall_all(estate: &Estate, now: i64) -> Vec<Drawer> {
        let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
        frame.hydration_level = HydrationLevel::Structured;
        frame.ordering = Ordering::ByEventTimeDesc;
        estate.recall(frame, now).collect_all()
    }

    /// Recall every unconfirmed row from an estate at `.full` hydration. Used by
    /// `promote` / `merge_drawers`, which immediately re-capture each row's
    /// content into the parent estate via `Estate::capture` (which rejects empty
    /// content). `.structured` would return `content = ""` and fail the capture
    /// guard for every row.
    pub(super) fn recall_all_full(estate: &Estate, now: i64) -> Vec<Drawer> {
        let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
        frame.hydration_level = HydrationLevel::Full;
        frame.ordering = Ordering::ByEventTimeDesc;
        estate.recall(frame, now).collect_all()
    }

    /// Resolve a drawer's wing and room display names from its parent_node_id
    /// via a NodeStore reference. Falls back to (None, "") when the store is
    /// absent or lookup fails (non-fatal). wing = None means the node tree
    /// could not be walked, and CaptureFrame falls through to the default wing.
    ///
    /// Node topology: root → wing (depth 1) → room (depth 2) →
    /// drawers. room_node.parent_id → wing_node.display_name.
    ///
    /// The NodeStore comes from the coordinator's `node_stores` registry —
    /// `estate.node_store` is `pub(crate)` in LocusKit and not accessible
    /// from this crate.
    pub(super) fn resolve_node_names(
        ns: Option<&Arc<locus_kit::node_store::NodeStore>>,
        drawer: &Drawer,
    ) -> (Option<String>, String) {
        let ns = match ns {
            Some(ns) => ns,
            None => return (None, String::new()),
        };
        let room_uuid = match Uuid::parse_str(&drawer.parent_node_id) {
            Ok(u) => u,
            Err(_) => return (None, String::new()),
        };
        let room_node = match ns.get_node(room_uuid) {
            Ok(Some(n)) => n,
            _ => return (None, String::new()),
        };
        let room_name = room_node.display_name.clone();
        // Walk one level up: room_node.parent_id is the wing node's UUID.
        let wing_name = room_node
            .parent_id
            .and_then(|wing_uuid| ns.get_node(wing_uuid).ok().flatten())
            .map(|wing_node| wing_node.display_name);
        (wing_name, room_name)
    }
}
