// EstateDeclarationClearError: why a stale plaintext declaration was not cleared.

use crate::estate_catalog::EstateCatalogError;
use super::EstatePostureMismatch;

/// The failures of `EstateOpenPosture::clear_plaintext_declaration`. The
/// manifest is kept in every case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstateDeclarationClearError {
    /// The database file contradicts the plaintext declaration.
    Contradicted(EstatePostureMismatch),
    /// The catalog refused or failed the unlink.
    Catalog(EstateCatalogError),
}
