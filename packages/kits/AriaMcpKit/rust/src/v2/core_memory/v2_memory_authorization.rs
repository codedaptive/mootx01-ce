use super::v2_core_memory_operation::V2CoreMemoryOperation;
use super::v2_memory_failure::V2MemoryFailure;
use super::v2_memory_operation_context::V2MemoryOperationContext;

/// The selected surface supplies caller and estate admission.  Keeping this
/// seam explicit prevents a v2 operation from inventing authorization from a
/// default estate or from silently dropping a denied row.
pub trait V2MemoryAuthorization: Send + Sync {
    fn authorize(&self, operation: V2CoreMemoryOperation, context: &V2MemoryOperationContext)
        -> Result<(), V2MemoryFailure>;
}
