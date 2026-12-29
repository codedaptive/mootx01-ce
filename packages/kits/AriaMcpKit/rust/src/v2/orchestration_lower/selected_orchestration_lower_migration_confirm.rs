//! The migration-confirmation mapping of `SelectedOrchestrationLower`: discard
//! outcomes, confirmation failures and the confirmation receipt.
use cognition_kit::{MigrationDiscardOutcome, MigrationDiscardStatus, RecipeError, RecipeRunError};
use uuid::Uuid;

use crate::v2::orchestration::{
    V2DiscardOutcome, V2DiscardOutcomeStatus, V2MigrationConfirmationData, V2OrchestrationFailure,
};

use super::SelectedOrchestrationLower;

impl<'a> SelectedOrchestrationLower<'a> {
    /// Maps CognitionKit's discard outcomes onto the wire's outcomes. The two
    /// enums have the same five variants, so the mapping is one-to-one. Duplicate
    /// ids were already collapsed by CognitionKit.
    pub(super) fn discard_outcomes(outcomes: Vec<MigrationDiscardOutcome>) -> Vec<V2DiscardOutcome> {
        outcomes
            .into_iter()
            .map(|outcome| V2DiscardOutcome {
                branch_id: outcome.branch_id,
                status: match outcome.status {
                    MigrationDiscardStatus::Discarded => V2DiscardOutcomeStatus::Discarded,
                    MigrationDiscardStatus::AlreadyDiscarded => V2DiscardOutcomeStatus::AlreadyDiscarded,
                    MigrationDiscardStatus::WinnerSkipped => V2DiscardOutcomeStatus::WinnerSkipped,
                    MigrationDiscardStatus::Unknown => V2DiscardOutcomeStatus::Unknown,
                    MigrationDiscardStatus::Failed => V2DiscardOutcomeStatus::Failed,
                },
            })
            .collect()
    }

    /// Maps a CognitionKit confirmation error onto the failure the wire renders.
    /// Only a `discard ...` action is a confirmation refusal, and only that text
    /// reaches the caller. The two `promote ...` actions belong to the winner
    /// guards, which the pre-checks in `confirm_migration` already cover. They are
    /// mapped here anyway so that no refusal is misreported.
    pub(super) fn confirmation_failure(error: RecipeRunError) -> V2OrchestrationFailure {
        match error {
            RecipeRunError::Recipe(RecipeError::SilentConceptLoss { .. }) => {
                V2OrchestrationFailure::DisqualifiedBranch
            }
            RecipeRunError::Recipe(RecipeError::UserConfirmationRequired { action })
                if action.starts_with("discard ") =>
            {
                V2OrchestrationFailure::ConfirmationRefused(action)
            }
            RecipeRunError::Recipe(RecipeError::UserConfirmationRequired { action })
                if action.starts_with("promote unknown branch ") =>
            {
                V2OrchestrationFailure::UnknownBranch
            }
            RecipeRunError::Recipe(RecipeError::UserConfirmationRequired { action })
                if action.starts_with("promote branch ") && action.contains(" in terminal status ") =>
            {
                V2OrchestrationFailure::TerminalBranch
            }
            _ => V2OrchestrationFailure::LowerUnavailable,
        }
    }

    /// Builds the confirmation receipt. A winner makes it `promoted`; no winner
    /// makes it a discard-only `discarded` receipt with no promoted id.
    pub(super) fn confirmed_data(
        promoted_branch_id: Option<Uuid>,
        discard_outcomes: Vec<V2DiscardOutcome>,
    ) -> V2MigrationConfirmationData {
        let status = if promoted_branch_id.is_some() { "promoted" } else { "discarded" };
        let discarded_branch_ids = discard_outcomes
            .iter()
            .filter_map(|outcome| {
                matches!(
                    outcome.status,
                    V2DiscardOutcomeStatus::Discarded | V2DiscardOutcomeStatus::AlreadyDiscarded
                )
                .then_some(outcome.branch_id)
            })
            .collect();
        V2MigrationConfirmationData { status, promoted_branch_id, discarded_branch_ids, discard_outcomes }
    }
}
