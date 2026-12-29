use crate::error::{RecipeError, RecipeRunError};

/// The action text of a `UserConfirmationRequired` refusal from `confirm_migration_promotion`.
/// That function returns `()` on success, so this helper takes a `Result<(), _>`. Any
/// other error, or `Ok`, fails the test and prints the value that was produced.
pub(in crate::migration_live) fn r135_refusal_action(result: Result<(), RecipeRunError>) -> String {
    match result {
        Err(RecipeRunError::Recipe(RecipeError::UserConfirmationRequired { action })) => action,
        other => panic!("expected UserConfirmationRequired refusal, got {other:?}"),
    }
}
