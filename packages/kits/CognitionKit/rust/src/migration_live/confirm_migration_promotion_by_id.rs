use genius_locus_kit::branches::{BranchError, BranchId};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;

use crate::error::{RecipeError, RecipeRunError, SubstrateError};

use super::branch_status_name::branch_status_name;
use super::discard_pass::discard_pass;
use super::refuse_terminal_losers::refuse_terminal_losers;
use super::MigrationDiscardOutcome;

/// Confirm promotion of a winning branch by id, then discard the named branches.
/// This is the id-addressed form of the human-gated second step (spec B-3).
/// Stateless callers, such as the MCP two-call pattern, use it. They carry the
/// branch ids that `run_migration_benchmark` emitted, not the `CoreReport` object.
///
/// A disqualified branch stays `Active` after the run, with its marker set. The
/// promotion refuses it: the promotion returns `BranchError::Disqualified`,
/// which maps to `RecipeError::SilentConceptLoss`. Nothing is discarded when the
/// promotion is refused. No client-supplied disqualification claim is accepted,
/// because a caller could omit one.
///
/// Guard order:
///   1. Resolve: an unknown `winner_branch_id` gives
///      `RecipeError::UserConfirmationRequired`, action `promote unknown branch {id}`.
///   2. Winner status: a `Discarded` winner gives `RecipeError::SilentConceptLoss`.
///      A `Won` or `Merged` winner gives `RecipeError::UserConfirmationRequired`,
///      action `promote branch {id} in terminal status {status}`.
///   3. Terminal losers (`refuse_terminal_losers`): the distinct ids in
///      `discard_branch_ids` are checked in sorted id-text order. The first one that is
///      `Won` or `Merged` refuses the whole call with
///      `RecipeError::UserConfirmationRequired`, action
///      `discard branch {id} in terminal status {status}`. Nothing is promoted and
///      nothing is discarded. An unknown id, a `Discarded` id and an `Active` id are
///      not refused here.
///   4. `neuron_kit::branch_ops::promote_branch(coord, winner_branch_id, handle, now)`
///      (`now` is epoch milliseconds, the unit the GLK verb stores). A disqualified
///      winner gives `RecipeError::SilentConceptLoss`, with no lost-concept detail.
///   5. Discard pass over `discard_branch_ids`. The outcome for each id is listed
///      in `MigrationDiscardStatus`. An id the coordinator does not hold is
///      reported as `Unknown`, not refused.
///
/// `{id}` is the lowercase hyphenated branch id. `{status}` is the lowercase status
/// name, `won` or `merged`.
///
/// The by-name form, `confirm_migration_promotion`, runs the same terminal-loser check
/// on the losers it names, as its guard 5, so both forms refuse a `Won` or `Merged`
/// loser with the same text. The two forms differ for a disqualified winner that has a
/// terminal loser. Here guard 3 runs before the promotion, so the loser text is given.
/// By name, the disqualified winner is refused first, with `SilentConceptLoss`.
///
/// Returns one outcome per distinct id in `discard_branch_ids`, sorted by the id's
/// text. The winner's id, if listed, is reported as `WinnerSkipped`.
pub fn confirm_migration_promotion_by_id(
    coord: &mut EstateCoordinator,
    winner_branch_id: BranchId,
    discard_branch_ids: &[BranchId],
    handle: &EstateHandle,
    now: i64,
) -> Result<Vec<MigrationDiscardOutcome>, RecipeRunError> {
    // Guard 1: an id the coordinator does not hold is unknown.
    let winner = coord.branch_handle_for(winner_branch_id).ok_or_else(|| {
        RecipeError::UserConfirmationRequired {
            action: format!("promote unknown branch {winner_branch_id}"),
        }
    })?;

    // Guard 2, C-5: a discarded branch is never promoted. A disqualified branch is
    // still Active here, and the promotion below refuses it.
    match winner.status() {
        genius_locus_kit::branches::BranchStatus::Active => {}
        genius_locus_kit::branches::BranchStatus::Discarded => {
            return Err(RecipeError::SilentConceptLoss {
                branch_id: winner_branch_id.to_string(),
                lost_concepts: vec![],
            }
            .into());
        }
        other => {
            return Err(RecipeError::UserConfirmationRequired {
                action: format!(
                    "promote branch {winner_branch_id} in terminal status {}",
                    branch_status_name(other)
                ),
            }
            .into());
        }
    }

    // Guard 3: a Won or Merged discard id refuses the whole call. Nothing has been
    // promoted or discarded at this point.
    refuse_terminal_losers(coord, discard_branch_ids)?;

    neuron_kit::branch_ops::promote_branch(coord, winner_branch_id, handle, now)
        .map_err(|e| match e {
            BranchError::Disqualified { .. } => RecipeRunError::from(RecipeError::SilentConceptLoss {
                branch_id: winner_branch_id.to_string(),
                lost_concepts: vec![],
            }),
            other => RecipeRunError::from(SubstrateError::new(
                "promote_branch",
                format!("{other:?}"),
            )),
        })?;

    // The promotion has succeeded, so the discard pass runs. It cannot discard the
    // winner, and it reports every id it was given.
    Ok(discard_pass(coord, Some(winner_branch_id), discard_branch_ids, now))
}
