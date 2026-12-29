// brain/scheduler/api/association_frame.rs — the brain-layer association frame.

use super::RowID;

/// Brain-layer association frame.
#[derive(Debug, Clone, PartialEq)]
pub struct AssociationFrame {
    pub a: RowID,
    pub b: RowID,
    pub weight: f64,
}
