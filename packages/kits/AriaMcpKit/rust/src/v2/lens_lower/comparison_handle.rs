//! `CoordinatorRecallLensLower::comparison_handle`: the comparison estate of overlap and divergence.

use crate::v2::recall_lens::V2RecallLensRequest;

use super::{required_uuid, CoordinatorRecallLensLower};

impl CoordinatorRecallLensLower {
    /// Resolve the comparison estate for `moot_lens_overlap` and
    /// `moot_lens_divergence`. Both lenses compare the selected estate with a
    /// SECOND estate the caller can read, so the id resolves only against the
    /// registered peers (`comparison_peers`). An id that names a mounted
    /// estate, an estate that is not open, or the selected estate itself is
    /// refused alike: a mount is open in the coordinator but not addressable
    /// from the wire, and comparing an estate with itself is not a reading
    /// (overlap 1, divergence 0 by construction) and would let a caller
    /// confirm the selected id through a lens.
    pub(super) fn comparison_handle(
        comparison_peers: &[genius_locus_kit::handle::EstateHandle],
        selected_estate_id: uuid::Uuid,
        request: &V2RecallLensRequest,
    ) -> Result<genius_locus_kit::handle::EstateHandle, ()> {
        let comparison_id = required_uuid(request, "comparison_estate_id")?;
        comparison_peers
            .iter()
            .find(|handle| uuid::Uuid::from_bytes(handle.estate_uuid) == comparison_id)
            .filter(|handle| uuid::Uuid::from_bytes(handle.estate_uuid) != selected_estate_id)
            .copied()
            .ok_or(())
    }
}
