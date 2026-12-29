use super::{RecipeError, SubstrateError};

/// The result of running a recipe: a recipe-level `RecipeError` (the closed
/// guard set) or a propagated `SubstrateError`. `RecipeError` covers the
/// recipe's own guards; the substrate error covers everything else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecipeRunError {
    /// A recipe-level guard failure (capability gate, duplicate plan, etc.).
    Recipe(RecipeError),
    /// A propagated substrate-operation failure.
    Substrate(SubstrateError),
}
