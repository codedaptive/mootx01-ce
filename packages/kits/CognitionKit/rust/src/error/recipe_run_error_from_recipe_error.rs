//! `From<RecipeError>` for `RecipeRunError`: a guard failure becomes the `Recipe` case.

use super::{RecipeError, RecipeRunError};

impl From<RecipeError> for RecipeRunError {
    fn from(e: RecipeError) -> Self {
        RecipeRunError::Recipe(e)
    }
}
