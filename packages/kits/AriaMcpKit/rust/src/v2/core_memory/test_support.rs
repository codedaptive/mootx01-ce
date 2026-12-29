//! The core_memory folder's test setup file, which holds its fakes so its
//! test files hold tests only: the denying `Harness` (used by three test
//! files) and the permitting answer-block fakes with their `deps` builder
//! (used by `execute_memory_search_tests.rs`).

use std::sync::Mutex;
use context_distill_lib::complete_content::ReferenceExpansionLimits;
use moot_product_identity::settings::ProductSettings;
use uuid::Uuid;
use crate::sensitivity_grant_ledger::SensitivityGrantLedger;
use crate::surfaced_recall_ledger::SurfacedRecallLedger;
use crate::v2::operation::V2OperationEffect;
use crate::v2::render::V2ResultMeta;
use super::{
    V2CoreMemoryDependencies, V2CoreMemoryOperation, V2CoreMemoryService, V2FileMemoryRequest,
    V2FiledMemory, V2Memory, V2MemoryAuthorization, V2MemoryClock, V2MemoryFailure, V2MemoryGetRequest,
    V2MemoryOperationContext, V2MemorySearchRequest, V2MemorySearchResult, V2SearchAnswerBlock, V2Sensitivity,
};

pub(super) struct Harness {
    pub ledger: SensitivityGrantLedger,
    pub surfaced: SurfacedRecallLedger,
    pub seen: Mutex<Vec<(V2CoreMemoryOperation, Option<V2Sensitivity>)>>,
}

impl Harness {
    pub fn new() -> Self {
        Self { ledger: SensitivityGrantLedger::new(), surfaced: SurfacedRecallLedger::new(), seen: Mutex::new(Vec::new()) }
    }
    pub fn dependencies(&self) -> V2CoreMemoryDependencies<'_> {
        V2CoreMemoryDependencies {
            service: self, authorization: self, clock: self,
            reference_expansion_limits: ReferenceExpansionLimits::from_settings(&ProductSettings::default()),
            sensitivity_ledger: &self.ledger, surfaced_recall_ledger: &self.surfaced,
            caller_identity: "test", meta: V2ResultMeta::incomplete("test", "digest", V2OperationEffect::Read),
        }
    }
    /// The id the ledger minted for the grant live at the harness clock's instant.
    pub(super) fn minted_grant_id(&self) -> Option<Uuid> {
        self.ledger.live_grant(1_000).map(|(_, id)| id)
    }
}

impl V2MemoryClock for Harness {
    fn now_millis(&self) -> i64 { 1_000 }
}
impl V2MemoryAuthorization for Harness {
    fn authorize(&self, operation: V2CoreMemoryOperation, context: &V2MemoryOperationContext) -> Result<(), V2MemoryFailure> {
        self.seen.lock().unwrap().push((operation, context.sensitivity_ceiling));
        Err(V2MemoryFailure::not_found())
    }
}
impl V2CoreMemoryService for Harness {
    fn file_memory(&self, _: &V2MemoryOperationContext, _: &V2FileMemoryRequest) -> Result<V2FiledMemory, V2MemoryFailure> { panic!("authorization denied") }
    fn search_memories(&self, _: &V2MemoryOperationContext, _: &V2MemorySearchRequest) -> Result<V2MemorySearchResult, V2MemoryFailure> { panic!("authorization denied") }
    fn get_memories(&self, _: &V2MemoryOperationContext, _: &V2MemoryGetRequest) -> Result<Vec<V2Memory>, V2MemoryFailure> { panic!("authorization denied") }
}

// Fake clock: always returns a fixed epoch millisecond.
pub(super) struct FixedClock;
impl V2MemoryClock for FixedClock {
    fn now_millis(&self) -> i64 { 1_700_000_000_000 }
}

// Fake authorization: always permits.
pub(super) struct PermitAll;
impl V2MemoryAuthorization for PermitAll {
    fn authorize(&self, _op: V2CoreMemoryOperation, _ctx: &V2MemoryOperationContext)
        -> Result<(), V2MemoryFailure> { Ok(()) }
}

// Fake service: returns a hard-coded V2MemorySearchResult carrying an
// answer_block so the execute_memory_search renderer can be exercised
// end-to-end without a real estate. File and get paths return not_found.
pub(super) struct FakeAnswerService;
impl V2CoreMemoryService for FakeAnswerService {
    fn file_memory(&self, _ctx: &V2MemoryOperationContext, _req: &V2FileMemoryRequest)
        -> Result<V2FiledMemory, V2MemoryFailure> { Err(V2MemoryFailure::not_found()) }

    fn get_memories(&self, _ctx: &V2MemoryOperationContext, _req: &V2MemoryGetRequest)
        -> Result<Vec<V2Memory>, V2MemoryFailure> { Err(V2MemoryFailure::not_found()) }

    fn search_memories(&self, _ctx: &V2MemoryOperationContext, _req: &V2MemorySearchRequest)
        -> Result<V2MemorySearchResult, V2MemoryFailure>
    {
        Ok(V2MemorySearchResult {
            span_rerank_registered: true,
            rows: vec![],
            answer_block: Some(V2SearchAnswerBlock {
                text: "fake synthesized answer".to_owned(),
                confidence: "intermediate".to_owned(),
                citation_ids: vec!["00000000-0000-0000-0000-000000000001".to_owned()],
                signals_m1: 0.9,
                signals_m2: 0.8,
                signals_m3: 0.7,
                signals_m4: true,
            }),
            degraded_stages: vec![],
        })
    }
}

pub(super) fn deps<'a>(
    service: &'a FakeAnswerService,
    auth: &'a PermitAll,
    clock: &'a FixedClock,
    sensitivity: &'a SensitivityGrantLedger,
    ledger: &'a SurfacedRecallLedger,
) -> V2CoreMemoryDependencies<'a> {
    V2CoreMemoryDependencies {
        service,
        authorization: auth,
        clock,
        reference_expansion_limits: ReferenceExpansionLimits::from_settings(
            &moot_product_identity::settings::ProductSettings::default(),
        ),
        sensitivity_ledger: sensitivity,
        surfaced_recall_ledger: ledger,
        caller_identity: "unit-test",
        meta: V2ResultMeta {
            build_id: "test-build".to_owned(),
            capability_digest: "test-digest".to_owned(),
            effect: V2OperationEffect::Read,
            completeness: "complete".to_owned(),
        },
    }
}
