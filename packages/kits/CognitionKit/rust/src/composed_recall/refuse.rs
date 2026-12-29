//! A configuration refusal.

use crate::error::RecipeError;

/// A refusal of `parameter` for `reason`.
pub(super) fn refuse(parameter: impl Into<String>, reason: impl Into<String>) -> RecipeError {
    RecipeError::InvalidConfiguration { parameter: parameter.into(), reason: reason.into() }
}
