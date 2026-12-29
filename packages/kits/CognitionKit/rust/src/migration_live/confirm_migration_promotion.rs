use genius_locus_kit::branches::{BranchError, BranchId};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;

use crate::error::{RecipeError, RecipeRunError, SubstrateError};
use crate::migration_orchestration::CoreReport;

use super::branch_status_name::branch_status_name;
use super::parse_branch_id::parse_branch_id;
use super::refuse_terminal_losers::refuse_terminal_losers;

/// Confirm promotion of the winning plan's branch into the estate and discard
/// the losers. This is the explicit human-gated second step (spec B-3).
/// `run_migration_benchmark` never promotes; this function does.
///
/// Branches resolve from the coordinator's retained registry, so the call works
/// across the stateless run-then-confirm boundary. The `CoreReport` carries the
/// branch ids the run surfaced, and the coordinator still holds the live branches.
///
/// Guard order. The first guard that fails returns, and no later guard runs:
///   1. A plan the C-13 gate disqualified: `RecipeError::SilentConceptLoss` (C-5: a
///      disqualified plan is never promoted). This runs before the loser check, so a
///      disqualified winner with a `Won` or `Merged` loser gets `SilentConceptLoss`.
///      The by-id form checks the loser first and gives the loser text.
///   2. A plan name the report does not hold: `RecipeError::UserConfirmationRequired`,
///      action `promote unknown plan '{name}'`.
///   3. The winner's branch id does not parse: the `SubstrateError` from
///      `parse_branch_id` (op `promote_branch`, text `bad branch id '{id}': {error}`).
///   4. The winner's branch status, read from the coordinator. `Discarded` gives
///      `RecipeError::SilentConceptLoss`. `Won` or `Merged` gives
///      `RecipeError::UserConfirmationRequired`, action
///      `promote branch {id} in terminal status {status}`. An id the coordinator does
///      not hold gives `RecipeError::UserConfirmationRequired`, action
///      `promote unknown branch {id}`. `{status}` is the lowercase name, `won` or
///      `merged`.
///   5. A loser branch that is `Won` or `Merged`: `RecipeError::UserConfirmationRequired`,
///      action `discard branch {id} in terminal status {status}`. The losers are
///      the other plans' branch ids, checked in sorted id-text order, and the first
///      refused one is named. Losers whose id does not parse are skipped here and in
///      step 7. Nothing is promoted and nothing is discarded.
///   6. The promotion. A disqualified winner, which is still `Active` with its marker
///      set, gives `RecipeError::SilentConceptLoss`. Any other error gives a
///      `SubstrateError` (op `promote_branch`).
///   7. The discard of every other plan's branch, in plan order. A discard error is
///      ignored.
pub fn confirm_migration_promotion(
    coord: &mut EstateCoordinator,
    report: &CoreReport,
    winner_plan_name: &str,
    handle: &EstateHandle,
    now: i64,
) -> Result<(), RecipeRunError> {
    // C-5: never promote a disqualified plan. The branch id comes from
    // plan_results (DisqualifiedCore carries only name + lost_concepts).
    if let Some(dq) = report
        .disqualified
        .iter()
        .find(|d| d.name == winner_plan_name)
    {
        let branch_id = report
            .plan_results
            .iter()
            .find(|p| p.name == winner_plan_name)
            .map(|p| p.branch_id.clone())
            .unwrap_or_default();
        return Err(RecipeError::SilentConceptLoss {
            branch_id,
            lost_concepts: dq.lost_concepts.clone(),
        }
        .into());
    }

    // Resolve the winner plan's branch; an unknown plan is a confirmation
    // error (the human is naming a branch the report never produced).
    let winner = report
        .plan_results
        .iter()
        .find(|p| p.name == winner_plan_name)
        .ok_or_else(|| RecipeError::UserConfirmationRequired {
            action: format!("promote unknown plan '{winner_plan_name}'"),
        })?;
    let winner_bid = parse_branch_id(&winner.branch_id)?;
    // C-5, defense in depth: check the coordinator's own branch status, not only the
    // caller-supplied `report.disqualified`, since a forged report could omit a
    // disqualified entry. A Discarded branch is never promoted. A disqualified branch
    // is still Active after the run, so this check passes it, and the promotion below
    // refuses it with BranchError::Disqualified.
    match coord.branch_handle_for(winner_bid).map(|b| b.status()) {
        Some(genius_locus_kit::branches::BranchStatus::Active) => {}
        Some(genius_locus_kit::branches::BranchStatus::Discarded) => {
            return Err(RecipeError::SilentConceptLoss {
                branch_id: winner.branch_id.clone(),
                lost_concepts: vec![],
            }
            .into());
        }
        Some(other) => {
            return Err(RecipeError::UserConfirmationRequired {
                action: format!(
                    "promote branch {winner_bid} in terminal status {}",
                    branch_status_name(other)
                ),
            }
            .into());
        }
        None => {
            return Err(RecipeError::UserConfirmationRequired {
                action: format!("promote unknown branch {winner_bid}"),
            }
            .into());
        }
    }
    // Guard 5: the same terminal-loser refusal as the by-id form, run before anything is
    // promoted or discarded. The losers are the other plans' ids in plan order. An id that
    // does not parse is skipped here and in the discard pass below.
    let loser_ids: Vec<BranchId> = report
        .plan_results
        .iter()
        .filter(|pr| pr.name != winner_plan_name)
        .filter_map(|pr| parse_branch_id(&pr.branch_id).ok())
        .collect();
    refuse_terminal_losers(coord, &loser_ids)?;

    neuron_kit::branch_ops::promote_branch(coord, winner_bid, handle, now)
        .map_err(|e| match e {
            BranchError::Disqualified { .. } => RecipeRunError::from(RecipeError::SilentConceptLoss {
                branch_id: winner.branch_id.clone(),
                lost_concepts: vec![],
            }),
            other => RecipeRunError::from(SubstrateError::new(
                "promote_branch",
                format!("{other:?}"),
            )),
        })?;

    // Discard the other plans' branches, in plan order. Discard sets each one to Discarded
    // and clears its disqualification marker. A discard error is ignored.
    for bid in loser_ids {
        let _ = coord.glk_discard_branch(bid, now);
    }
    Ok(())
}
