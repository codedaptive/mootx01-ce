// audit/recovery/row_mismatch.rs — one row where a rebuilt projection and its
// reference disagree.

use super::super::projection::{UnifiedProjectionKey, UnifiedRowProjection};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RowMismatch {
    pub key: UnifiedProjectionKey,
    pub expected: Option<UnifiedRowProjection>,
    pub rebuilt: Option<UnifiedRowProjection>,
}
