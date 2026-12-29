//! `Display` for `DistilledRecallError`.

use std::fmt;

use super::DistilledRecallError;

impl fmt::Display for DistilledRecallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // The crate's `<Type>.<case>: <detail>` form, as `RecipeError` uses.
            DistilledRecallError::LearnedProviderUnavailable(reason) => {
                write!(f, "DistilledRecallError.learnedProviderUnavailable: {reason}")
            }
            // A pass-through: the GLK error's own text, nothing added.
            DistilledRecallError::Recall(inner) => fmt::Display::fmt(inner, f),
        }
    }
}
