//! `SelectedV2Authorization`'s `V2MemoryAuthorization` impl, which admits every operation.

use super::SelectedV2Authorization;

impl crate::v2::core_memory::V2MemoryAuthorization for SelectedV2Authorization {
    fn authorize(
        &self,
        _operation: crate::v2::core_memory::V2CoreMemoryOperation,
        _context: &crate::v2::core_memory::V2MemoryOperationContext,
    ) -> Result<(), crate::v2::core_memory::V2MemoryFailure> { Ok(()) }
}
