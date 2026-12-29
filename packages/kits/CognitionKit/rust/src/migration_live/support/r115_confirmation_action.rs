use crate::error::{RecipeError, RecipeRunError};
use crate::migration_live::MigrationDiscardOutcome;

/// The action text of a `UserConfirmationRequired` refusal. Any other error, or an
/// `Ok` result, fails the test and prints the value that was produced.
pub(in crate::migration_live) fn r115_confirmation_action(
    result: Result<Vec<MigrationDiscardOutcome>, RecipeRunError>,
) -> String {
    match result {
        Err(RecipeRunError::Recipe(RecipeError::UserConfirmationRequired { action })) => action,
        other => panic!("expected UserConfirmationRequired refusal, got {other:?}"),
    }
}
