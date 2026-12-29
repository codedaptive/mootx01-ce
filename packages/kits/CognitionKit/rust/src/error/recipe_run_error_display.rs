use std::fmt;

use super::RecipeRunError;

impl fmt::Display for RecipeRunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RecipeRunError::Recipe(e) => write!(f, "{e}"),
            RecipeRunError::Substrate(e) => write!(f, "{e}"),
        }
    }
}
