use context_distill_lib::complete_content::ReferenceExpansionLimits;

use crate::{
    sensitivity_grant_ledger::SensitivityGrantLedger,
    surfaced_recall_ledger::SurfacedRecallLedger,
    v2::render::V2ResultMeta,
};

use super::v2_core_memory_service::V2CoreMemoryService;
use super::v2_memory_authorization::V2MemoryAuthorization;
use super::v2_memory_clock::V2MemoryClock;

pub struct V2CoreMemoryDependencies<'a> {
    pub service: &'a dyn V2CoreMemoryService,
    pub authorization: &'a dyn V2MemoryAuthorization,
    pub clock: &'a dyn V2MemoryClock,
    /// Caller-supplied bounds carried unchanged into distilled memory rendering.
    pub reference_expansion_limits: ReferenceExpansionLimits,
    pub sensitivity_ledger: &'a SensitivityGrantLedger,
    pub surfaced_recall_ledger: &'a SurfacedRecallLedger,
    pub caller_identity: &'a str,
    pub meta: V2ResultMeta,
}
