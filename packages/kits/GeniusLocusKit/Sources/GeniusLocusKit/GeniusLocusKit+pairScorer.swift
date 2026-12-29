// GeniusLocusKit+pairScorer.swift — GeniusLocusKit
//
// LOAD and RETRY: the pair scorer for a rerank (lifecycle overview: CrossEncoderLifecycle.swift).

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit

extension GeniusLocusKit {

    /// The scorer for the lane at `now`, and whether THIS call loaded it
    /// (`coldLoad`), or the `CrossEncoderStage.Reason` the stage reports.
    /// Resident: marks it used and returns it. Idle: loads it. Off: the
    /// recorded reason. Retrying: `temporarily_unavailable` without an
    /// attempt before the retry time, a fresh attempt after it. A failed load
    /// records the next retry time (`CrossEncoderTimings.retryWaitSeconds`)
    /// and logs it. `holding` counts the call as a use until
    /// `endCrossEncoderUse(for:)`, so an idle release never takes the scorer
    /// mid-query.
    ///
    /// `lane` is the caller's lane: the recall lane's scorer is this
    /// lifecycle's, loaded on `encoder.compute_unit`, and the bulk lane
    /// (whole-pool cross scoring under the developer signal log) shares it
    /// while `encoder.bulk_compute_unit` matches. Otherwise the bulk lane
    /// gets its own scorer on its unit (`bulkPairScorer(profile:for:)`),
    /// outside the lifecycle and never held.
    internal func pairScorer(
        profile: CrossEncoderProfile, for handle: EstateHandle, now: Date, holding: Bool = false,
        lane: EncoderLane = .recall
    ) async -> PairScorerLoad {
        if lane == .bulk, !encoderComputeUnits.sharesOneEncoder {
            return await bulkPairScorer(profile: profile, for: handle)
        }
        if pairScorers[handle] == nil { activateCrossEncoder(for: handle) }
        switch pairScorers[handle] {
        case nil:
            return .unavailable(CrossEncoderStage.Reason.capabilityOff)
        case .off(let reason)?:
            return .unavailable(reason)
        case .resident?:
            return touchResident(handle, now: now, holding: holding)
        case .loading(let task, _, _)?:
            // A concurrent first rerank: wait for the load in flight, then
            // read what it left.
            _ = try? await task.value
            if case .resident? = pairScorers[handle] {
                return touchResident(handle, now: now, holding: holding)
            }
            return .unavailable(CrossEncoderStage.Reason.temporarilyUnavailable)
        case .retrying(let directory, let failures, let retryAt)?:
            guard now >= retryAt else {
                return .unavailable(CrossEncoderStage.Reason.temporarilyUnavailable)
            }
            return await load(profile: profile, from: directory, for: handle, failuresSoFar: failures, now: now, holding: holding)
        case .idle(let directory)?:
            return await load(profile: profile, from: directory, for: handle, failuresSoFar: 0, now: now, holding: holding)
        }
    }

    /// Mark the resident scorer used at `now` (a registered scorer keeps its
    /// never-idle stamp) and count the hold when asked.
    private func touchResident(_ handle: EstateHandle, now: Date, holding: Bool) -> PairScorerLoad {
        guard case .resident(let scorer, let directory, let lastUsed, let inFlight)? = pairScorers[handle] else {
            return .unavailable(CrossEncoderStage.Reason.modelUnavailable)
        }
        pairScorers[handle] = .resident(
            scorer: scorer, directory: directory,
            lastUsed: directory == nil ? lastUsed : now, inFlight: holding ? inFlight + 1 : inFlight)
        return .loaded(scorer: scorer, coldLoad: false)
    }

    /// Build the scorer from `directory` and record the outcome: resident on
    /// success, retrying with the next wait on failure.
    private func load(
        profile: CrossEncoderProfile, from directory: URL, for handle: EstateHandle,
        failuresSoFar: Int, now: Date, holding: Bool
    ) async -> PairScorerLoad {
#if MOOTX01_CROSS_ENCODER
        let uuid = handle.estateUUID.uuidString.lowercased()
        func failed(_ error: any Error) -> PairScorerLoad {
            let failures = failuresSoFar + 1
            let wait = crossEncoderTimings.retryWaitSeconds(afterFailures: failures)
            pairScorers[handle] = .retrying(directory: directory, failures: failures, retryAt: now.addingTimeInterval(wait))
            GLKLog.kit.warning(
                "mootx01 cross encoder: estate \(uuid, privacy: .public) \(profile.modelID, privacy: .public) load failed (\(String(describing: error), privacy: .public)); temporarily unavailable, reranking skipped, retry in \(Int(wait), privacy: .public) s (attempt \(failures, privacy: .public))"
            )
            return .unavailable(CrossEncoderStage.Reason.temporarilyUnavailable)
        }
        func loaded(_ scorer: any PairScorer, unit: String) -> PairScorerLoad {
            pairScorers[handle] = .resident(scorer: scorer, directory: directory, lastUsed: now, inFlight: holding ? 1 : 0)
            GLKLog.kit.notice(
                "mootx01 cross encoder: estate \(uuid, privacy: .public) loaded \(profile.modelID, privacy: .public) (\(scorer.backend, privacy: .public)) on \(unit, privacy: .public) from \(directory.path, privacy: .public)"
            )
            return .loaded(scorer: scorer, coldLoad: true)
        }
        let maker = pairScorerMaker, unit = encoderComputeUnits.unit(for: .recall), context = runtimeAccountingContext
        let task = Task {
            try await Self.makePairScorer(
                profile: profile, unit: unit, directory: directory, maker: maker, runtimeAccounting: context)
        }
        pairScorers[handle] = .loading(task, directory: directory, failures: failuresSoFar)
        do {
            let scorer = try await task.value
            // A close that ran during the load dropped the slot; do not bring it back.
            guard case .loading? = pairScorers[handle] else {
                return .unavailable(CrossEncoderStage.Reason.modelUnavailable)
            }
            // The unit the model was loaded for, so a fallback is never silent.
            let unit = await scorer.computePlacement()?.description ?? "default"
            return loaded(scorer, unit: unit)
        } catch {
            guard case .loading? = pairScorers[handle] else {
                return .unavailable(CrossEncoderStage.Reason.modelUnavailable)
            }
            return failed(error)
        }
#else
        return .unavailable(CrossEncoderStage.Reason.capabilityOff)
#endif
    }
}
