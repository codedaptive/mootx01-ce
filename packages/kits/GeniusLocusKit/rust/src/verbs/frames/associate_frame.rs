// associate_frame.rs: the associate verb's frame.

use super::RowId;

/// Associate frame.
#[derive(Debug, Clone, PartialEq)]
pub struct AssociateFrame {
    pub a: RowId,
    pub b: RowId,
    /// Weight of the association, nominally in [0, 1]; not validated. GLK
    /// passes it to LocusKit's `Estate::associate`, which does not read or
    /// store it.
    pub weight: f64,
}

// f64 does not derive Eq, so AssociateFrame's PartialEq is the
// strongest equality the type carries; downstream usage that needs
// total equality must canonicalise the weight first.
