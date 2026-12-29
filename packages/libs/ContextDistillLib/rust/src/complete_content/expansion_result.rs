//! The text and refusal of one reference expansion.

use super::reference_expansion_error::ReferenceExpansionError;

pub(super) struct ExpansionResult {
    pub(super) text: String,
    pub(super) error: Option<ReferenceExpansionError>,
}
