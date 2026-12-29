import AriaMCPWire

extension AriaSurfaceRequest {
    var toolName: String {
        switch self {
        case .help: return "moot_help"
        case .fileMemory: return "moot_file_memory"
        case .memorySearch: return "moot_memory_search"
        case .memoryList: return AriaV2MemoryListRequest.toolName
        case .memoryGet: return "moot_memory_get"
        case .transcriptRecall: return AriaV2TranscriptRecallRequest.toolName
        case .similarRecall: return AriaV2SimilarRecallRequest.toolName
        case .recallLens(let request): return request.operation.rawValue
        case .synthesize: return AriaV2OrchestrationOperation.synthesize.rawValue
        case .dream: return AriaV2Dream.toolName
        case .migrationRun: return AriaV2OrchestrationOperation.runMigration.rawValue
        case .migrationConfirm: return AriaV2OrchestrationOperation.confirmMigration.rawValue
        case .federatedRecall: return AriaV2OrchestrationOperation.federatedSearch.rawValue
        case .huntContradictions: return AriaV2Contradictions.huntToolName
        case .proposeContradictions: return AriaV2Contradictions.proposeToolName
        case .connectionSearch: return AriaV2KnowledgeJournalOperation.connectionSearch.rawValue
        case .connectionMap: return AriaV2KnowledgeJournalOperation.connectionMap.rawValue
        case .connectionProposals: return AriaV2KnowledgeJournalOperation.connectionProposals.rawValue
        case .fileFact: return AriaV2KnowledgeJournalOperation.fileFact.rawValue
        case .factSearch: return AriaV2KnowledgeJournalOperation.factSearch.rawValue
        case .retireFact: return AriaV2KnowledgeJournalOperation.retireFact.rawValue
        case .reviewFact: return AriaV2KnowledgeJournalOperation.reviewFact.rawValue
        case .factTimeline: return AriaV2KnowledgeJournalOperation.factTimeline.rawValue
        case .writeJournal: return AriaV2KnowledgeJournalOperation.writeJournal.rawValue
        case .readJournal: return AriaV2KnowledgeJournalOperation.readJournal.rawValue
        case .monitoringSet: return AriaV2MonitoringSet.toolName
        case .monitoringStatus: return AriaV2MonitoringInspection.toolName
        case .recallSettingStatus(let request): return request.setting.statusToolName
        case .recallSettingSet(let request): return request.setting.setToolName
        case .jevJudgeStatus: return AriaV2JevJudge.statusToolName
        case .jevJudgeSet: return AriaV2JevJudge.setToolName
        case .factQualityLevelStatus: return AriaV2FactQualityLevel.statusToolName
        case .factQualityLevelSet: return AriaV2FactQualityLevel.setToolName
        case .estatePing: return AriaV2EstateDiagnosticOperation.estatePing.rawValue
        case .estateStatus: return AriaV2EstateDiagnosticOperation.estateStatus.rawValue
        case .estateMap: return AriaV2EstateDiagnosticOperation.estateMap.rawValue
        case .drainStatus: return AriaV2EstateDiagnosticOperation.drainStatus.rawValue
        case .rebuildStatus: return AriaV2EstateDiagnosticOperation.rebuildStatus.rawValue
        case .timingReport: return AriaV2EstateDiagnosticOperation.timingReport.rawValue
        case .listLenses: return AriaV2CognitionCatalogService.lensesToolName
        case .listRecipes: return AriaV2CognitionCatalogService.recipesToolName
        case .updateMemory: return "moot_update_memory"
        case .withdrawMemory: return "moot_withdraw_memory"
        case .eraseMemory: return "moot_erase_memory"
        case .confirmMemory: return "moot_confirm_memory"
        case .moveMemory: return "moot_move_memory"
        case .linkMemories: return "moot_link_memories"
        case .reviewTunnel: return "moot_review_tunnel"
        case .dataMobility(let request): return request.tool
        }
    }
}
