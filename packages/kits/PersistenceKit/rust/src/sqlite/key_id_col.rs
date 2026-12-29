//! The column carrying a row's key identifier.

use super::*;

/// The column carrying a row's key identifier. Present on every table
/// that declares protected columns; absent elsewhere, which is exactly
/// why the seam must not stamp it onto an unprotected table.
pub(crate) const KEY_ID_COL: &str = "keyID";
