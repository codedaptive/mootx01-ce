//! The ceiling-gated drawer read of the selected memory mutation authority.

use uuid::Uuid;

use crate::v2::memory_mutations::{V2MemoryMutationAdmission, V2MemoryMutationError};

/// The stored drawer, inside the caller's sensitivity ceiling. An
/// above-ceiling row is `NotFound`, like an absent one (oracle-closure:
/// the caller cannot distinguish an absent ID from a restricted one).
pub(super) fn readable_drawer(
    authority: &super::SelectedMemoryMutationAuthority<'_>,
    admission: &V2MemoryMutationAdmission,
    memory_id: Uuid,
) -> Result<locus_kit::drawer::Drawer, V2MemoryMutationError> {
    let drawer = authority.stored_drawer(admission, memory_id)?;
    if drawer.adjective_sensitivity().raw_value() > admission.maximum_sensitivity.raw_value() {
        return Err(V2MemoryMutationError::NotFound);
    }
    Ok(drawer)
}
