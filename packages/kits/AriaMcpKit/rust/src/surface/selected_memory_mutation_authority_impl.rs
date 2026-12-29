//! `SelectedMemoryMutationAuthority`'s inherent impl: the stored-drawer lookup.

use super::*;

impl SelectedMemoryMutationAuthority<'_> {
    /// The stored drawer whose id is `memory_id` in either spelling, or
    /// `NotFound`. The spellings come from `locus_kit::id_binding::id_spellings`
    /// (uppercase, which Swift writes, then lowercase, which Rust writes), so a
    /// drawer either port filed is found.
    pub(super) fn stored_drawer(
        &self,
        admission: &crate::v2::memory_mutations::V2MemoryMutationAdmission,
        memory_id: Uuid,
    ) -> Result<locus_kit::drawer::Drawer, crate::v2::memory_mutations::V2MemoryMutationError> {
        use crate::v2::memory_mutations::V2MemoryMutationError;
        let coord = self.registry.default.coord.lock()
            .map_err(|_| V2MemoryMutationError::Unavailable)?;
        let estate = coord.estate_for(&admission.estate_handle)
            .map_err(|_| V2MemoryMutationError::Unavailable)?;
        locus_kit::id_binding::id_spellings(&memory_id)
            .into_iter()
            .find_map(|id| estate.drawer_by_id(&id).ok().flatten())
            .ok_or(V2MemoryMutationError::NotFound)
    }
}
