// mutate_frame.rs: the mutate verb's frame.

use super::{MutationKind, RowId};

/// Mutate frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MutateFrame {
    pub row_id: RowId,
    pub kind: MutationKind,
    pub payload: Option<String>,
}
