// glk_promote_branch.rs — the coordinator's promote verb: every post-derivation
// branch row re-captured into the parent through the GLK capture path.

use locus_kit::drawer::Drawer;

use crate::coordinator::EstateCoordinator;
use crate::handle::EstateHandle;
use crate::intake::WriteMode;

use super::{BranchError, BranchId, BranchStatus, EstateBranch};

impl EstateCoordinator {
    /// Promote a tracked branch into the estate addressed by `handle`,
    /// re-capturing every post-derivation row into the parent and
    /// transitioning the branch to `Won`.
    /// Guards, in order: `handle` must name an open estate; the branch must be
    /// tracked; it must be `Active` (`NotActive`); it must not carry a
    /// disqualification marker (`Disqualified`); `handle` must address the
    /// branch's parent estate (E-2).
    ///
    /// Capture routes through `capture_with_mode(Regular)` so promoted rows
    /// are enqueued for BM25/vector encoding. A bare `Estate::capture` would
    /// bypass the coordinator's encode queue and leave promoted memories
    /// dark for semantic search.
    pub fn glk_promote_branch(
        &mut self,
        branch_id: BranchId,
        handle: &EstateHandle,
        now: i64,
    ) -> Result<usize, BranchError> {
        let target_uuid = self
            .estate_for(handle)
            .map_err(|_| BranchError::EstateNotOpen)?
            .estate_uuid();

        // Phase 1 — extract the post-derivation rows (and their resolved room
        // names) under an immutable borrow of the branch, so the borrow ends
        // before `capture_with_mode` takes `&mut self`.
        let new_rows: Vec<_> = {
            let branch = self
                .branches
                .get(&branch_id)
                .ok_or(BranchError::NotTracked { branch_id })?;
            // Lifecycle guard: only an Active branch may be promoted. A DISCARDED
            // branch (e.g. one the CognitionKit migration benchmark discarded after
            // a silent-concept-loss disqualification) must stay unpromotable for any
            // caller holding its id (CognitionKit C-5).
            if branch.status() != BranchStatus::Active {
                return Err(BranchError::NotActive { branch_id, status: branch.status() });
            }
            // Disqualification guard: an Active branch carrying a marker is refused
            // before the target check. Only discard clears the marker, and discard
            // moves the branch out of Active, so this refusal holds until then.
            if let Some(reason) = branch.disqualification_reason() {
                return Err(BranchError::Disqualified { branch_id, reason: reason.to_owned() });
            }
            if branch.parent_estate_uuid() != target_uuid {
                return Err(BranchError::PromotionTargetMismatch { branch_id });
            }
            // `.full` recall: each promoted row is re-captured into the parent
            // estate (which requires non-empty content).
            let rows: Vec<Drawer> = EstateBranch::recall_all_full(&branch.branch_estate, now)
                .into_iter()
                .filter(|row| !branch.snapshot_ids.contains(&row.id))
                .collect();
            // Resolve wing and room names while the branch estate is still borrowed;
            // the drawer stores node ids, not names. Non-default-wing rows must land
            // in their own wing after promotion, not in the default wing.
            let resolved: Vec<(Drawer, Option<String>, String)> = rows
                .into_iter()
                .map(|row| {
                    let (wing, room) = EstateBranch::resolve_node_names(
                        branch.branch_estate.node_store(), &row,
                    );
                    (row, wing, room)
                })
                .collect();
            resolved
        };

        // Phase 2 — capture each post-derivation row through the coordinator's
        // GLK-level verb so the encode queue (BM25/vector lane) is fed.
        for (row, wing, room) in &new_rows {
            self.capture_with_mode(
                handle,
                EstateBranch::capture_frame_from(row, wing.as_deref(), room),
                now,
                WriteMode::Regular,
            )
            .map_err(BranchError::from)?;
        }

        // Phase 3 — transition the branch to Won. This mutably borrows
        // self.branches again, which is safe because Phase 2 holds no branch ref.
        let branch = self
            .branches
            .get_mut(&branch_id)
            .ok_or(BranchError::NotTracked { branch_id })?;
        branch.status = BranchStatus::Won;
        // Promoted rows now live in the parent estate; the branch copy is
        // redundant. Release it, keeping the O(1) Won shell.
        branch.release_rows(now);

        Ok(new_rows.len())
    }
}
