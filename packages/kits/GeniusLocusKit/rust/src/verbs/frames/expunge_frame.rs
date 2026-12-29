// expunge_frame.rs: the expunge verb's frame.

use super::RowId;

/// Expunge frame. Confirmation is a required precondition: a false value
/// raises `VerbError::ExpungeNotConfirmed` at the surface before dispatch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpungeFrame {
    pub row_id: RowId,
    pub reason: String,
    pub confirmation: bool,
}
