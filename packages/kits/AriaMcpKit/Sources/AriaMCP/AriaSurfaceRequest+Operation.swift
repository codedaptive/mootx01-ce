import AriaMCPWire

extension AriaSurfaceRequest {
    var operation: AriaOperation {
        switch self {
        case .help: return .help
        case .fileMemory: return .fileMemory
        case .memorySearch: return .memorySearch
        case .memoryList: return .memoryList
        case .memoryGet: return .memoryGet
        case .transcriptRecall: return .transcriptRecall
        case .similarRecall: return .similarRecall
        case .recallLens: return .typedRecall
        case .synthesize: return .synthesize
        case .dream: return .dream
        case .migrationRun: return .migrationRun
        case .migrationConfirm: return .migrationConfirm
        case .federatedRecall: return .federatedRecall
        case .huntContradictions: return .huntContradictions
        case .proposeContradictions: return .proposeContradictions
        case .connectionSearch: return .connectionSearch
        case .connectionMap: return .connectionMap
        case .connectionProposals: return .connectionProposals
        case .fileFact: return .fileFact
        case .factSearch: return .factSearch
        case .retireFact: return .retireFact
        case .reviewFact: return .reviewFact
        case .factTimeline: return .factTimeline
        case .writeJournal: return .writeJournal
        case .readJournal: return .readJournal
        case .monitoringSet: return .monitoringSet
        case .monitoringStatus: return .monitoringStatus
        case .recallSettingStatus(let request): return request.setting == .effort ? .recallEffortStatus : .recallCandidatePickStatus
        case .recallSettingSet(let request): return request.setting == .effort ? .recallEffortSet : .recallCandidatePickSet
        case .jevJudgeStatus: return .jevJudgeStatus
        case .jevJudgeSet: return .jevJudgeSet
        case .factQualityLevelStatus: return .factQualityLevelStatus
        case .factQualityLevelSet: return .factQualityLevelSet
        case .estatePing: return .estatePing
        case .estateStatus: return .estateStatus
        case .estateMap: return .estateMap
        case .drainStatus: return .drainStatus
        case .rebuildStatus: return .rebuildStatus
        case .timingReport: return .timingReport
        case .listLenses: return .listLenses
        case .listRecipes: return .listRecipes
        case .updateMemory: return .updateMemory
        case .withdrawMemory: return .withdrawMemory
        case .eraseMemory: return .eraseMemory
        case .confirmMemory: return .confirmMemory
        case .moveMemory: return .moveMemory
        case .linkMemories: return .linkMemories
        case .reviewTunnel: return .reviewTunnel
        case .dataMobility(let request):
            switch request {
            case .vaultExport: return .vaultExport
            case .vaultImport: return .vaultImport
            case .vaultJob: return .vaultJob
            case .reindex: return .reindex
            case .reclassifyFDC, .reclassifyFDCScorer: return .reclassifyFDC
            case .palaceImport: return .palaceImport
            case .jsonImport: return .jsonImport
            case .fileDataset: return .fileDataset
            case .datasetQuery: return .datasetQuery
            case .datasetStats: return .datasetStats
            case .vaultStatus: return .vaultStatus
            case .vaultReconcile: return .vaultReconcile
            }
        }
    }
}
