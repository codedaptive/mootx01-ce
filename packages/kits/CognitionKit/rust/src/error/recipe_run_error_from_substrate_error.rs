//! `From<SubstrateError>` for `RecipeRunError`: a substrate failure becomes the `Substrate` case.

use super::{RecipeRunError, SubstrateError};

impl From<SubstrateError> for RecipeRunError {
    fn from(e: SubstrateError) -> Self {
        RecipeRunError::Substrate(e)
    }
}
