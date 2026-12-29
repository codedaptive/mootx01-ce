use super::*;

/// A decoded v2 operation. Its identity, rather than a public name, drives
/// shared policy decisions.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum SurfaceRequest {
    Help(crate::v2::help::V2HelpRequest),
    FileMemory(crate::v2::core_memory::V2FileMemoryRequest),
    MemorySearch(crate::v2::core_memory::V2MemorySearchRequest),
    MemoryGet(crate::v2::core_memory::V2MemoryGetRequest),
    MemoryList(crate::v2::memory_list::MemoryListRequest),
    ContradictionHunt(crate::v2::contradictions::V2ContradictionHuntRequest),
    ContradictionProposal(crate::v2::contradictions::V2ContradictionProposalRequest),
    MemoryMutation(MemoryMutationRequest),
    KnowledgeJournal(KnowledgeJournalRequest),
    CognitionCatalog {
        operation: crate::v2::cognition_catalog::CognitionCatalogOperation,
        request: crate::v2::cognition_catalog::CognitionCatalogRequest,
    },
    Recall(crate::v2::recall_lens::V2RecallLensRequest),
    Synthesize(crate::v2::orchestration::V2SynthesizeRequest),
    Dream(crate::v2::dream::V2DreamRequest),
    MigrationRun(crate::v2::orchestration::V2RunMigrationRequest),
    MigrationConfirm(crate::v2::orchestration::V2ConfirmMigrationRequest),
    FederatedRecall(crate::v2::orchestration::V2FederatedSearchRequest),
    EstateDiagnostics {
        operation: crate::v2::estate_diagnostics::EstateDiagnosticsOperation,
        request: crate::v2::estate_diagnostics::EstateDiagnosticsRequest,
    },
    VaultLifecycle(VaultLifecycleRequest),
    TranscriptRecall(crate::v2::transcript_recall::V2TranscriptRecallRequest),
    SimilarRecall(crate::v2::similar_recall::V2SimilarRecallRequest),
    MonitoringSet(crate::v2::monitoring_set::V2MonitoringSetRequest),
    RecallSettingStatus(crate::v2::recall_settings::V2RecallSettingStatusRequest),
    RecallSettingSet(crate::v2::recall_settings::V2RecallSettingSetRequest),
    JevJudgeStatus(crate::v2::jev_judge::V2JevJudgeStatusRequest),
    JevJudgeSet(crate::v2::jev_judge::V2JevJudgeSetRequest),
    FactQualityLevelStatus(crate::v2::fact_quality_level::V2FactQualityLevelStatusRequest),
    FactQualityLevelSet(crate::v2::fact_quality_level::V2FactQualityLevelSetRequest),
    MonitoringStatus,
}
