// estate_branch_lifecycle.rs — EstateBranch's terminal transitions and the
// parent comparison: discard, row release, diff and merge.

use std::collections::BTreeSet;

use super::{BranchError, BranchStatus, DifferentialReport, EstateBranch, MergeReport};

impl EstateBranch {
    /// Transition the branch to `Discarded`, clear its disqualification marker
    /// and release its heavy row store. Discarded is terminal, so the marker
    /// has no further meaning and `is_disqualified()` reads false afterwards.
    /// The status shell is retained in the coordinator registry so a later
    /// promote or merge is refused as `NotActive` (CognitionKit C-5). The O(rows)
    /// copied content is freed, so a derive→discard loop accumulates no row
    /// copies. No caller reads a discarded branch's rows.
    pub(crate) fn set_discarded(&mut self, now: i64) {
        self.status = BranchStatus::Discarded;
        self.disqualification_reason = None;
        self.release_rows(now);
    }

    /// Drop the branch estate's copied rows, replacing it with a fresh empty
    /// estate and clearing the snapshot set. Called on every terminal
    /// transition (discard / promote / merge) after any work that needs the
    /// rows has completed. Reduces a terminal branch to an O(1) status shell.
    /// Best-effort: if a fresh empty estate cannot be built the rows are left
    /// in place (correctness over reclamation).
    pub(super) fn release_rows(&mut self, now: i64) {
        if let Ok(empty) = Self::new_branch_estate(self.branch_id, now) {
            self.branch_estate = empty;
            self.snapshot_ids.clear();
        }
        // Also drop the branch's Arc to its parent estate's store. A
        // branch-of-branch's `parent_estate` is an Arc share of its parent
        // branch's in-memory store (derive: `parent_branch.branch_estate().clone()`),
        // so a terminal child would otherwise keep that entire parent store
        // alive. Every `parent_estate` read (E-2 uuid validation, merge capture)
        // happens on an Active branch strictly before this runs; promoted/merged
        // rows live in the shared store, which the coordinator/parent holds
        // independently, so they survive. Replaced with an empty estate (not
        // lowered to Option) so `parent_estate` accessors stay total.
        if let Ok(empty) = Self::new_branch_estate(self.branch_id, now) {
            self.parent_estate = empty;
        }
    }

    /// Compare the current branch state to the derivation snapshot.
    pub fn compare_to_parent(&self, now: i64) -> DifferentialReport {
        let current_ids: BTreeSet<String> = self.recall(now).into_iter().map(|d| d.id).collect();
        let new_in_branch: Vec<String> = current_ids
            .difference(&self.snapshot_ids)
            .cloned()
            .collect();
        let withdrawn_in_branch: Vec<String> = self
            .snapshot_ids
            .difference(&current_ids)
            .cloned()
            .collect();
        DifferentialReport {
            new_in_branch,
            modified_in_branch: Vec::new(),
            withdrawn_in_branch,
        }
    }

    /// Cherry-pick branch rows into the parent by branch-estate ID; transition
    /// to `Merged`. Driven by the coordinator's `glk_merge_drawers`.
    pub(crate) fn merge_drawers(
        &mut self,
        drawer_ids: &[String],
        now: i64,
    ) -> Result<MergeReport, BranchError> {
        // `.full` recall: each cherry-picked row is re-captured into the parent
        // estate (which requires non-empty content).
        let rows = Self::recall_all_full(&self.branch_estate, now);
        let mut merged = Vec::new();
        let mut skipped = Vec::new();
        for id in drawer_ids {
            match rows.iter().find(|r| &r.id == id) {
                Some(row) => {
                    // Resolve both wing and room so non-default-wing rows keep
                    // their wing instead of falling back to the default wing on merge.
                    let (wing, room) = Self::resolve_node_names(
                        self.branch_estate.node_store(), row,
                    );
                    self.parent_estate.capture(
                        Self::capture_frame_from(row, wing.as_deref(), &room),
                        now,
                    )?;
                    merged.push(id.clone());
                }
                None => skipped.push(id.clone()),
            }
        }
        self.status = BranchStatus::Merged;
        // Selected rows now live in the parent; release the branch copy,
        // keeping the O(1) Merged shell.
        self.release_rows(now);
        Ok(MergeReport {
            merged,
            conflicts: Vec::new(),
            skipped,
        })
    }
}
