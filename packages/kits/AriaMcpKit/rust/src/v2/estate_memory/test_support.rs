//! Setup shared by the estate-memory tests: an authorization that admits every
//! operation and a fixed clock.
use crate::v2::core_memory::{V2CoreMemoryOperation, V2MemoryAuthorization, V2MemoryClock, V2MemoryFailure, V2MemoryOperationContext};

pub(super) struct Allow;
impl V2MemoryAuthorization for Allow {
    fn authorize(&self, _: V2CoreMemoryOperation, _: &V2MemoryOperationContext) -> Result<(), V2MemoryFailure> {
        Ok(())
    }
}

pub(super) struct FixedClock;
impl V2MemoryClock for FixedClock {
    fn now_millis(&self) -> i64 { 1_700_000_000_000 }
}
