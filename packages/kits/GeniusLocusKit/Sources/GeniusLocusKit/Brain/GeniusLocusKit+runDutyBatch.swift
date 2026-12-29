import Foundation
import CorpusKitProviders
import LocusKit
import MootProductIdentity
import OSLog
import QueueKit
import SubstrateTypes

public extension GeniusLocusKit {
    internal func runDutyBatch(
        _ kind: DutyKind, in handle: EstateHandle, now: Date, retrainReason: RetrainBasisReason = .censusDebt
    ) async throws -> (units: Int, subject: SubjectBackfillReport?, gaveWay: Bool, advanced: Bool, retrain: DutyRetrainOutcome) {
        if kind == .rootRebuild, roomRollupsLanded[handle] == nil { return (0, nil, false, false, .noRetrainRan) }
        guard !foregroundGate.isBusy else { return (0, nil, true, false, .noRetrainRan) }
        switch kind {
        case .spanEncode:
            let (encoded, gaveWay) = try await DutyBatchStep.spanEncodeBatch.run {
                try await spanEncodeBatchOutcome(handle: handle, now: now)
            }
            if gaveWay { return (encoded, nil, true, encoded > 0, .noRetrainRan) }
            if encoded < (await provisionedEncoderBatch(for: handle)) {
                let estate = try estate(for: handle)
                if try await DutyBatchStep.spanDebt.run({ try await estate.countSpanIndexDebt() }) == 0,
                   try await DutyBatchStep.centroidRebuild.run({
                       try await settleContainerCentroids(handle, now: now)
                   }) {
                    return (encoded + 1, nil, false, true, .noRetrainRan)
                }
            }
            return (encoded, nil, false, encoded > 0, .noRetrainRan)
        case .subjectBackfill:
            guard subjectProducers[handle] != nil else { return (0, nil, false, false, .noRetrainRan) }
            let report = try await subjectBackfillSweep(
                handle, batchLimit: dutyLimits(for: handle).subjectBackfillBatch, now: now)
            return (report.written, report, false, report.written > 0, .noRetrainRan)
        case .factsBackfill:
            let (written, advanced, gaveWay) = try await DutyBatchStep.factsBackfill.run {
                try await runFactsBackfillBatch(handle, now: now)
            }
            return (written, nil, gaveWay, advanced, .noRetrainRan)
        case .factExtraction:
            let completed = try await runFactExtractionBatch(
                handle, limit: dutyLimits(for: handle).factExtractionBatch, now: now).completedSources
            return (completed, nil, false, completed > 0, .noRetrainRan)
        case .roomTopics:
            let reports = try await DutyBatchStep.roomTopics.run {
                try await runRoomTopicsBatch(handle, limit: 1, now: now)
            }
            let completed = reports.values.filter(\.completed).count
            return (completed, nil, foregroundGate.isBusy, completed > 0, .noRetrainRan)
        case .latticeScore:
            guard let activation = latticeScorers[handle] else { return (0, nil, false, false, .noRetrainRan) }
            let report = try await DutyBatchStep.latticeBatch.run {
                try await runLatticeScoreBatch(handle, scorer: activation.scorer,
                    catalog: activation.catalog, policy: activation.policy, limit: 32, now: now)
            }
            let paid = report.scored + report.negative
            return (paid, nil, report.gaveWay || foregroundGate.isBusy, paid > 0, .noRetrainRan)
        case .wingLexicon:
            let built = try await DutyBatchStep.wingLexicon.run { try await runWingLexiconBatch(handle, now: now) }
            return (built, nil, foregroundGate.isBusy, built > 0, .noRetrainRan)
        case .retrainBasis:
            let openGeneration = derivedRebuildGenerations[handle]
            var retrains = retrainReason == .vocabularyDrift
            if !retrains {
                retrains = try await DutyBatchStep.retrainDebt.run { try await basisRetrainOwed(for: handle) }
            }
            if retrains {
                let complete = try await DutyBatchStep.retrainBasis.run { try await reindexCorpus(handle: handle, now: now) }
                return (complete ? 1 : 0, nil, false, complete, complete ? .completed : .degraded)
            }
            guard let corpus = corpusKits[handle] else { return (0, nil, false, false, .noRetrainRan) }
            let ran = try await DutyBatchStep.retrainBasis.run {
                try await drainProviderTraining(corpus, in: handle, since: openGeneration, now: now)
            }
            dutyBatchRan(.retrainBasis, in: handle)
            return (ran, nil, false, ran > 0, .noRetrainRan)
        case .anomalySweep:
            let (scored, gaveWay) = try await anomalySweepBatchOutcome(
                handle, limit: dutyLimits(for: handle).anomalySweepChests, now: now)
            return (scored, nil, gaveWay, scored > 0, .noRetrainRan)
        case .chestRebin:
            let rebinned = try await runChestRebinBatch(handle, limit: dutyLimits(for: handle).chestRebinBatch, now: now)
            return (rebinned, nil, foregroundGate.isBusy, rebinned > 0, .noRetrainRan)
        case .rootRebuild:
            let gate = foregroundGate
            switch try await DutyBatchStep.rootRebuild.run({
                try await rebuildPendingRoots(handle, now: now, shouldContinue: { gate.rootRebuildMayContinue })
            }) {
            case .cleared: return (1, nil, false, true, .noRetrainRan)
            case .notCleared: return (0, nil, false, false, .noRetrainRan)
            case .discarded: return (0, nil, true, false, .noRetrainRan)
            }
        }
    }
}
