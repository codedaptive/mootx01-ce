import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateTypes

extension GeniusLocusKit {
    func factExtractionWorkStatus(_ handle: EstateHandle, now: Date, until shouldContinue: () -> Bool) async throws -> FactExtractionWorkStatus? {
        let estate = try estate(for: handle)
        var status = FactExtractionWorkStatus()
        status.runnable = try await estate.countFactExtractionDebt()
        let recipeID = factExtractorRecipeIDs[handle]
        status.extractorRegistered = recipeID != nil
        status.rejected = try await estate.countFactExtractionRejected()
        guard try await factExtractionPermitted(for: handle) else {
            status.disabled = status.runnable; status.runnable = 0; status.workerReason = "featureDisabled"
            return status
        }
        status.upgradesOwed = try await providerUpgradeOwedCount(handle, taskID: FactDerivationAdapter.taskID)
        let context = try await preferredWorkerContext(for: handle, taskID: FactDerivationAdapter.taskID)
        var states: [String: FactExtractionProgress] = [:]
        var excluded: Set<String> = []
        var excludedInDebt = 0
        if let queue = dreamingQueues[handle] {
            let checkpoints = try QueueCheckpointStore(queue: queue)
            var candidates: [FactExtractionProgress] = []
            for payload in try await checkpoints.payloads(stream: Self.factWorkStream) {
                guard shouldContinue() else { return nil }
                let state = try JSONDecoder().decode(FactExtractionProgress.self, from: payload)
                if state.outcome == .completed { continue }
                guard recipeID.map({ state.recipeID == $0 }) ?? true else { continue }
                candidates.append(state)
            }
            var sources: [String: Drawer] = [:]
            let sourceIDs = candidates.map(\.sourceID)
            for start in stride(from: 0, to: sourceIDs.count, by: 500) {
                for drawer in try await estate.getDrawers(ids: Array(sourceIDs[start..<min(start + 500, sourceIDs.count)])) {
                    sources[drawer.id] = drawer
                }
            }
            for state in candidates {
                guard shouldContinue() else { return nil }
                guard let source = sources[state.sourceID],
                      source.isFactExtractionSource,
                      Self.factSourceDigest(source.content) == state.sourceDigest,
                      source.contentKind.rawValue == state.contentKind else { continue }
                if state.outcome == .completedEmpty || (state.readyToPublish && state.candidates.isEmpty && source.areFactsExtracted) {
                    status.completedEmpty += 1
                }
                guard !source.areFactsExtracted else { continue }
                states[source.id] = state
                var excludedHere = false
                if state.leaseUntil > now.timeIntervalSince1970 {
                    status.inFlight += 1; excludedHere = true
                } else if state.outcome == .notApplicable {
                    status.notApplicable += 1; excludedHere = true
                } else if state.outcome == .rejected {
                    excludedHere = true
                } else if (state.partialPasses ?? 0) >= 2 {
                    status.blocked += 1; excludedHere = true
                } else if state.nextAttemptAt > now.timeIntervalSince1970 {
                    if state.outcome == .blockedProvider {
                        status.blocked += 1
                        if status.blockedReason == nil, !state.reason.isEmpty { status.blockedReason = state.reason }
                    }
                    else {
                        status.retrying += 1
                        let at = Date(timeIntervalSince1970: state.nextAttemptAt)
                        if status.nextRetryAt.map({ at < $0 }) ?? true { status.nextRetryAt = at }
                    }
                    excludedHere = true
                }
                if excludedHere, excluded.insert(source.id).inserted, !source.content.isEmpty { excludedInDebt += 1 }
                if (state.nextStart > 0 || (state.partialPasses ?? 0) > 0) && !state.outcome.isTerminal { status.partial += 1 }
            }
        }
        let debtCount = status.runnable
        status.runnable -= excluded.count
        guard let context else {
            let owed = max(0, debtCount - excludedInDebt)
            if owed > 0 {
                guard shouldContinue() else { return nil }
                if !status.extractorRegistered { status.blocked += owed; status.runnable -= owed }
                else {
                    let eligibility = try await localExecutionEligibility(for: handle, taskID: FactDerivationAdapter.taskID)
                    if !eligibility.runnable {
                        status.waitingResource += owed; status.runnable -= owed
                        if status.workerReason == nil { status.workerReason = eligibility.reason }
                    }
                }
            }
            status.runnable = max(0, status.runnable)
            return status
        }
        let clock = EpochMillis.from(now)
        var cursor: String?
        while true {
            let pending = try await estate.factExtractionDebtBatch(limit: 256, afterDrawerID: cursor)
            guard !pending.isEmpty else { break }
            cursor = pending.last?.id
            for source in pending where !excluded.contains(source.id) {
                guard shouldContinue() else { return nil }
                let typed = factExtractors[handle].map { $0 is any ShapedFactExtractor }
                    ?? !context.configuration.catalog.contains { $0.taskID == FactDerivationAdapter.taskID && $0.shapeIDs.contains(FactDerivationAdapter.shapeID) }
                let work = typed ? FactDerivationAdapter.typedWorkKey(estateID: handle.estateUUID.uuidString.lowercased(), source: source)
                    : FactDerivationAdapter.workKey(estateID: handle.estateUUID.uuidString.lowercased(), source: source)
                let shapes = Set(typed ? FactShapeCatalog.shapes.map(\.id) : [FactDerivationAdapter.shapeID])
                let choice = try await context.status(work: work, shapeIDs: shapes,
                    firstOwedAt: states[source.id]?.coordinationFirstOwedAt ?? clock, now: clock)
                if status.workerReason == nil { status.selectedDeviceID = choice.selectedDeviceID; status.workerReason = choice.reason }
                switch choice.execution {
                case .waitingResource: status.waitingResource += 1; status.runnable -= 1
                case .deferred: status.deferred += 1; status.runnable -= 1
                case .disabled: status.disabled += 1; status.runnable -= 1
                case .unavailable: status.blocked += 1; status.runnable -= 1
                case .local:
                    if !status.extractorRegistered { status.blocked += 1; status.runnable -= 1 }
                }
            }
        }
        status.runnable = max(0, status.runnable)
        return status
    }
}
