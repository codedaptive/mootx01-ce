import AriaMCPWire
import ServingLib

// One function body of about 155 lines (`decode(name:arguments:)`, a single
// switch over every public name); splitting it would change its logic, so
// this file stays over the 150-line limit.

/// Decodes selected v2 names into their typed requests.  Admission is owned
/// by `ToolProjection`; this decoder owns the operation-specific contract.
enum AriaSurfaceDecoder {
    static func decode(name: String, arguments: [String: JSONValue]) throws -> AriaSurfaceRequest {
        let object = JSONValue.object(arguments)
        switch name {
        case "moot_help":
            return .help(try AriaV2HelpRequest(arguments: object))
        case "moot_file_memory":
            return .fileMemory(try AriaV2FileMemoryRequest(arguments: object))
        case "moot_memory_search":
            return .memorySearch(try AriaV2MemorySearchRequest(arguments: object))
        case AriaV2MemoryListRequest.toolName:
            return .memoryList(try AriaV2MemoryListRequest(arguments: object))
        case "moot_memory_get":
            return .memoryGet(try AriaV2MemoryGetRequest(arguments: object))
        case AriaV2TranscriptRecallRequest.toolName:
            return .transcriptRecall(try AriaV2TranscriptRecallRequest(arguments: object))
        case AriaV2SimilarRecallRequest.toolName:
            return .similarRecall(try AriaV2SimilarRecallRequest(arguments: object))
        case AriaV2RecallLensOperation.recallPrecise.rawValue:
            return .recallLens(try AriaV2RecallLensRequest(tool: name, arguments: object))
        case AriaV2RecallLensOperation.recallTemporal.rawValue:
            return .recallLens(try AriaV2RecallLensRequest(tool: name, arguments: object))
        case AriaV2RecallLensOperation.recallConnected.rawValue:
            return .recallLens(try AriaV2RecallLensRequest(tool: name, arguments: object))
        case AriaV2RecallLensOperation.recallScoped.rawValue:
            return .recallLens(try AriaV2RecallLensRequest(tool: name, arguments: object))
        case AriaV2RecallLensOperation.recallComposed.rawValue:
            return .recallLens(try AriaV2RecallLensRequest(tool: name, arguments: object))
        case AriaV2RecallLensOperation.recallShaped.rawValue:
            return .recallLens(try AriaV2RecallLensRequest(tool: name, arguments: object))
        case AriaV2RecallLensOperation.recallDistilled.rawValue:
            return .recallLens(try AriaV2RecallLensRequest(tool: name, arguments: object))
        case AriaV2RecallLensOperation.recallVague.rawValue:
            return .recallLens(try AriaV2RecallLensRequest(tool: name, arguments: object))
        case AriaV2RecallLensOperation.recallWalk.rawValue:
            return .recallLens(try AriaV2RecallLensRequest(tool: name, arguments: object))
        case AriaV2RecallLensOperation.lensKeystones.rawValue,
             AriaV2RecallLensOperation.lensConstellation.rawValue,
             AriaV2RecallLensOperation.lensFreeAssociation.rawValue,
             AriaV2RecallLensOperation.lensBias.rawValue,
             AriaV2RecallLensOperation.lensCohesion.rawValue,
             AriaV2RecallLensOperation.lensContradiction.rawValue,
             AriaV2RecallLensOperation.lensThemeWeather.rawValue,
             AriaV2RecallLensOperation.lensLatentThemes.rawValue,
             AriaV2RecallLensOperation.lensDrift.rawValue,
             AriaV2RecallLensOperation.lensTrustSynthesis.rawValue,
             AriaV2RecallLensOperation.lensPartialCue.rawValue,
             AriaV2RecallLensOperation.lensAnticipate.rawValue,
             AriaV2RecallLensOperation.lensNodeMotion.rawValue,
             AriaV2RecallLensOperation.lensSuccessors.rawValue,
             AriaV2RecallLensOperation.lensOverlap.rawValue,
             AriaV2RecallLensOperation.lensDivergence.rawValue,
             AriaV2RecallLensOperation.lensAssociations.rawValue,
             AriaV2RecallLensOperation.lensConcepts.rawValue,
             AriaV2RecallLensOperation.lensApriori.rawValue,
             AriaV2RecallLensOperation.lensMoment.rawValue,
             AriaV2RecallLensOperation.lensRhythm.rawValue,
             AriaV2RecallLensOperation.lensPrecedence.rawValue,
             AriaV2RecallLensOperation.lensComplexity.rawValue:
            return .recallLens(try AriaV2RecallLensRequest(tool: name, arguments: object))
        case AriaV2OrchestrationOperation.synthesize.rawValue:
            return .synthesize(try AriaV2SynthesizeRequest(arguments: object))
        case AriaV2Dream.toolName:
            return .dream(try AriaV2Dream.Request(arguments: object))
        case AriaV2OrchestrationOperation.runMigration.rawValue:
            return .migrationRun(try AriaV2RunMigrationRequest(arguments: object))
        case AriaV2OrchestrationOperation.confirmMigration.rawValue:
            return .migrationConfirm(try AriaV2ConfirmMigrationRequest(arguments: object))
        case AriaV2OrchestrationOperation.federatedSearch.rawValue:
            return .federatedRecall(try AriaV2FederatedSearchRequest(arguments: object))
        case AriaV2Contradictions.huntToolName:
            return .huntContradictions(try AriaV2Contradictions.HuntRequest(arguments: object))
        case AriaV2Contradictions.proposeToolName:
            return .proposeContradictions(try AriaV2Contradictions.ProposeRequest(arguments: object))
        case AriaV2KnowledgeJournalOperation.connectionSearch.rawValue:
            return .connectionSearch(try AriaV2ConnectionSearchRequest(arguments: object))
        case AriaV2KnowledgeJournalOperation.connectionMap.rawValue:
            return .connectionMap(try AriaV2ConnectionMapRequest(arguments: object))
        case AriaV2KnowledgeJournalOperation.connectionProposals.rawValue:
            return .connectionProposals(try AriaV2ConnectionProposalsRequest(arguments: object))
        case AriaV2KnowledgeJournalOperation.fileFact.rawValue:
            return .fileFact(try AriaV2FileFactRequest(arguments: object))
        case AriaV2KnowledgeJournalOperation.factSearch.rawValue:
            return .factSearch(try AriaV2FactSearchRequest(arguments: object))
        case AriaV2KnowledgeJournalOperation.retireFact.rawValue:
            return .retireFact(try AriaV2RetireFactRequest(arguments: object))
        case AriaV2KnowledgeJournalOperation.reviewFact.rawValue:
            return .reviewFact(try AriaV2ReviewFactRequest(arguments: object))
        case AriaV2KnowledgeJournalOperation.factTimeline.rawValue:
            return .factTimeline(try AriaV2FactTimelineRequest(arguments: object))
        case AriaV2KnowledgeJournalOperation.writeJournal.rawValue:
            return .writeJournal(try AriaV2WriteJournalRequest(arguments: object))
        case AriaV2KnowledgeJournalOperation.readJournal.rawValue:
            return .readJournal(try AriaV2ReadJournalRequest(arguments: object))
        case AriaV2MonitoringSet.toolName:
            return .monitoringSet(try AriaV2MonitoringSet.Request(arguments: object))
        case AriaV2MonitoringInspection.toolName:
            return .monitoringStatus(try AriaV2MonitoringInspection.Request(arguments: arguments))
        case AriaV2RecallSettings.effortStatusToolName:
            return .recallSettingStatus(try AriaV2RecallSettings.StatusRequest(setting: .effort, arguments: arguments))
        case AriaV2RecallSettings.effortSetToolName:
            return .recallSettingSet(try AriaV2RecallSettings.SetRequest(setting: .effort, arguments: object))
        case AriaV2RecallSettings.candidatePickStatusToolName:
            return .recallSettingStatus(try AriaV2RecallSettings.StatusRequest(setting: .candidatePick, arguments: arguments))
        case AriaV2RecallSettings.candidatePickSetToolName:
            return .recallSettingSet(try AriaV2RecallSettings.SetRequest(setting: .candidatePick, arguments: object))
        case AriaV2JevJudge.statusToolName:
            return .jevJudgeStatus(try AriaV2JevJudge.StatusRequest(arguments: arguments))
        case AriaV2JevJudge.setToolName:
            return .jevJudgeSet(try AriaV2JevJudge.SetRequest(arguments: object))
        case AriaV2FactQualityLevel.statusToolName:
            return .factQualityLevelStatus(try AriaV2FactQualityLevel.StatusRequest(arguments: arguments))
        case AriaV2FactQualityLevel.setToolName:
            return .factQualityLevelSet(try AriaV2FactQualityLevel.SetRequest(arguments: object))
        case AriaV2EstateDiagnosticOperation.estatePing.rawValue:
            return .estatePing(try AriaV2EstateDiagnosticsRequest(arguments: object))
        case AriaV2EstateDiagnosticOperation.estateStatus.rawValue:
            return .estateStatus(try AriaV2EstateDiagnosticsRequest(arguments: object))
        case AriaV2EstateDiagnosticOperation.estateMap.rawValue:
            return .estateMap(try AriaV2EstateDiagnosticsRequest(arguments: object))
        case AriaV2EstateDiagnosticOperation.drainStatus.rawValue:
            return .drainStatus(try AriaV2EstateDiagnosticsRequest(arguments: object))
        case AriaV2EstateDiagnosticOperation.rebuildStatus.rawValue:
            return .rebuildStatus(try AriaV2EstateDiagnosticsRequest(arguments: object))
        case AriaV2EstateDiagnosticOperation.timingReport.rawValue:
            return .timingReport(try AriaV2EstateDiagnosticsRequest(arguments: object))
        case AriaV2CognitionCatalogService.lensesToolName:
            return .listLenses(try AriaV2CognitionCatalogRequest(arguments: object))
        case AriaV2CognitionCatalogService.recipesToolName:
            return .listRecipes(try AriaV2CognitionCatalogRequest(arguments: object))
        case "moot_update_memory":
            return .updateMemory(try AriaV2UpdateMemoryRequest(arguments: object))
        case "moot_withdraw_memory":
            return .withdrawMemory(try AriaV2WithdrawMemoryRequest(arguments: object))
        case "moot_erase_memory":
            return .eraseMemory(try AriaV2EraseMemoryRequest(arguments: object))
        case "moot_confirm_memory":
            return .confirmMemory(try AriaV2ConfirmMemoryRequest(arguments: object))
        case "moot_move_memory":
            return .moveMemory(try AriaV2MoveMemoryRequest(arguments: object))
        case "moot_link_memories":
            return .linkMemories(try AriaV2LinkMemoriesRequest(arguments: object))
        case "moot_review_tunnel":
            return .reviewTunnel(try AriaV2ReviewTunnelRequest(arguments: object))
        case "moot_reindex", "moot_reclassify_fdc", "moot_palace_import", "moot_json_import",
             "moot_file_dataset", "moot_dataset_query", "moot_dataset_stats",
             "moot_vault_export", "moot_vault_import", "moot_vault_job",
             "moot_vault_status", "moot_vault_reconcile":
            return .dataMobility(try AriaV2DataMobilityRequest.decode(tool: name, arguments: object))
        default:
            throw JSONRPCError(
                code: JSONRPCErrorCode.methodNotFound,
                message: "Unknown tool: \(AriaV2InvalidArgument.echo(name))"
            )
        }
    }
}
