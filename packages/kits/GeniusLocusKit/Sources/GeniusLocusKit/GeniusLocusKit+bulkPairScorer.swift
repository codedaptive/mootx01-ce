// GeniusLocusKit+bulkPairScorer.swift — GeniusLocusKit
//
// The bulk lane's own cross-encoder scorer (the stage's surface: GeniusLocusKit+CrossEncoderLimits.swift).

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit

public extension GeniusLocusKit {

    /// The bulk lane's own scorer while `encoder.bulk_compute_unit` differs
    /// from `encoder.compute_unit`: built on the first bulk request on the
    /// bulk unit (a concurrent request awaits the same load) and held until
    /// close. The lane it serves is a developer-log run of many recalls, not
    /// a queue, so there is no queue-empty point to release it at; it exists
    /// only while an operator has chosen another unit and the log is on. A
    /// failed load degrades that recall and is not cached, so the next one
    /// tries again. A load that finishes after the estate closed (or closed
    /// and reopened) serves its own request and is not cached.
    internal func bulkPairScorer(profile: CrossEncoderProfile, for handle: EstateHandle) async -> PairScorerLoad {
        switch bulkPairScorers[handle] {
        case .loaded(let scorer)?: return .loaded(scorer: scorer, coldLoad: false)
        case .loading(let task)?:
            if let scorer = await task.value { return .loaded(scorer: scorer, coldLoad: false) }
            return .unavailable(CrossEncoderStage.Reason.modelUnavailable)
        case nil: break
        }
#if MOOTX01_CROSS_ENCODER
        let unit = encoderComputeUnits.unit(for: .bulk), context = runtimeAccountingContext
        let maker = pairScorerMaker
        guard let directory = modelDirectoryResolver.encoderModelDirectory(for: profile.modelID) else {
            return .unavailable(CrossEncoderStage.Reason.modelUnavailable)
        }
        let openGeneration = derivedRebuildGenerations[handle] // read before any await
        // The slot is set before the first suspension, so a second bulk request awaits this load.
        let task = Task<(any PairScorer)?, Never> {
            do {
                let scorer = try await Self.makePairScorer(
                    profile: profile, unit: unit, directory: directory, maker: maker, runtimeAccounting: context)
                let placement = await scorer.computePlacement()?.description ?? "default"
                GLKLog.kit.notice(
                    "cross encoder: \(profile.modelID, privacy: .public) bulk lane requested \(unit.rawValue, privacy: .public), loaded on \(placement, privacy: .public) (estate: \(handle.estateUUID, privacy: .public))"
                )
                return scorer
            } catch {
                GLKLog.kit.warning(
                    "cross encoder: \(profile.modelID, privacy: .public) bulk lane on \(unit.rawValue, privacy: .public) unavailable (\(String(describing: error), privacy: .public)) (estate: \(handle.estateUUID, privacy: .public))"
                )
                return nil
            }
        }
        bulkPairScorers[handle] = .loading(task)
        let scorer = await task.value
        if isStillOpen(handle, since: openGeneration),
           case .loading(let current)? = bulkPairScorers[handle], current == task {
            bulkPairScorers[handle] = scorer.map { .loaded($0) }
        }
        guard let scorer else { return .unavailable(CrossEncoderStage.Reason.modelUnavailable) }
        return .loaded(scorer: scorer, coldLoad: true)
#else
        return .unavailable(CrossEncoderStage.Reason.capabilityOff)
#endif
    }
}
