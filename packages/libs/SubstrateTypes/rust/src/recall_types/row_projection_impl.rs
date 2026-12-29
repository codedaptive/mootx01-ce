use crate::fingerprint256::Fingerprint256;
use crate::hlc::HLC;
use crate::lattice_anchor::LatticeAnchor;
use crate::row::RowId;

use super::RowProjection;

impl RowProjection {
    /// Build a projection from its parts. No validation: `row_state` is stored as given.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        row_id: RowId,
        capture_hlc: HLC,
        fingerprint: Fingerprint256,
        lattice: LatticeAnchor,
        bitmaps: (u64, u64, u64),
        row_state: u8,
    ) -> Self {
        Self { row_id, capture_hlc, fingerprint, lattice, bitmaps, row_state }
    }
}
