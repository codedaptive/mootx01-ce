//! `TemporalCacheKey` construction.

use super::TemporalCacheKey;
use crate::types::RowHandle;
use substrate_types::AsOfCoordinate;

impl TemporalCacheKey {
    pub(super) fn new(handle: RowHandle, as_of: AsOfCoordinate) -> Self {
        TemporalCacheKey { handle, as_of }
    }
}
