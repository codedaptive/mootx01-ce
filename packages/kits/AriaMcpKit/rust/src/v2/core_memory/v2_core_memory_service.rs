use crate::surfaced_recall_ledger::SurfacedRecallLedger;

use super::v2_file_memory_request::V2FileMemoryRequest;
use super::v2_filed_memory::V2FiledMemory;
use super::v2_memory::V2Memory;
use super::v2_memory_failure::V2MemoryFailure;
use super::v2_memory_get_request::V2MemoryGetRequest;
use super::v2_memory_operation_context::V2MemoryOperationContext;
use super::v2_memory_search_request::V2MemorySearchRequest;
use super::v2_memory_search_result::V2MemorySearchResult;

/// The only execution seam available to this module.  Its production adapter
/// calls typed `EstateCoordinator`/GeniusLocus methods; the adapter belongs to
/// selected-surface wiring because an `EstateCoordinator` cannot be created
/// from an MCP request and owns host registrations.  No method accepts or
/// returns an untyped runner payload.
pub trait V2CoreMemoryService: Send + Sync {
    fn file_memory(
        &self,
        context: &V2MemoryOperationContext,
        request: &V2FileMemoryRequest,
    ) -> Result<V2FiledMemory, V2MemoryFailure>;

    fn search_memories(
        &self,
        context: &V2MemoryOperationContext,
        request: &V2MemorySearchRequest,
    ) -> Result<V2MemorySearchResult, V2MemoryFailure>;

    /// This service is responsible for applying the same authorization and
    /// provenance/redaction gate to an absent and an inaccessible id.  The
    /// caller receives only authorized rows, so no existence oracle escapes
    /// through this v2 projection.
    /// Mark surfaced rows as USED so the dreaming daemon's reward sweep can
    /// assign reward 1.0 to their trace rows.
    ///
    /// Defaulted to a no-op: a service with no estate behind it (the test
    /// fakes) has no traces to reward. The estate-backed implementation does
    /// the real work, and it is the ARIA layer that calls this — the
    /// coordinator supplies `mark_recall_used` but never invokes it itself.
    fn mark_dereferenced(
        &self,
        _context: &V2MemoryOperationContext,
        _memory_ids: &[uuid::Uuid],
        _ledger: &SurfacedRecallLedger,
    ) {
    }

    fn get_memories(
        &self,
        context: &V2MemoryOperationContext,
        request: &V2MemoryGetRequest,
    ) -> Result<Vec<V2Memory>, V2MemoryFailure>;
}
