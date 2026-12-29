//! The recipe's report of a GLK verb failure.

use crate::error::{RecipeRunError, SubstrateError};

/// A GLK verb failure as the recipe reports it.
pub(super) fn substrate(operation: &str, error: impl std::fmt::Debug) -> RecipeRunError {
    RecipeRunError::Substrate(SubstrateError::new(operation, format!("{error:?}")))
}
