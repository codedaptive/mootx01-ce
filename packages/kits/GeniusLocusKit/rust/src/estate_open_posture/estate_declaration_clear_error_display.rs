// EstateDeclarationClearError text: the inner error's, unchanged.

use std::fmt;

use super::EstateDeclarationClearError;

impl fmt::Display for EstateDeclarationClearError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Contradicted(error) => error.fmt(f),
            Self::Catalog(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for EstateDeclarationClearError {}
