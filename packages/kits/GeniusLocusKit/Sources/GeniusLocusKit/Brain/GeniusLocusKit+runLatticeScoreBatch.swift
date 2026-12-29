import Foundation
import LatticeLib
import LocusKit
import PersistenceKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// One bounded, opt-in review pass. Capture's deterministic FDC anchor is
    /// never changed here. Negative and unsupported attempts remain immutable
    /// attempt records, while complete scored results enter derivation acceptance.
    func runLatticeScoreBatch(_ handle: EstateHandle, scorer: any LatticeScorer,
                              catalog: LatticeLabelCatalog, policy: LatticeScorePolicy,
                              limit requestedLimit: Int = 32, now: Date, executionRequest: LocalExecutionRequest = .backgroundBatch) async throws -> LatticeScoreBatchReport {
        let limit = executionRequest == .foregroundSingleSource ? min(1, requestedLimit) : requestedLimit
        guard limit > 0, limit <= 32, !catalog.labels.isEmpty,
              catalog.catalogID == policy.catalogID,
              policy.qualityRanks[scorer.policyProfileID] != nil,
              policy.minimumScoreByProfile[scorer.policyProfileID] != nil else {
            throw LatticeScoreError.invalidPolicy
        }
        guard try await featurePreference(taskID: LatticeSuggestionAdapter.taskID, for: handle).enabled else {
            return .init(scanned: 0, scored: 0, negative: 0, deferred: 0)
        }
        let clock = EpochMillis.from(now)
        let checkpoints = try await factCheckpoints(handle)
        guard let lease = try checkpoints.acquireDrainLease(stream: DutyKind.latticeScore.streamID) else {
            return .init(scanned: 0, scored: 0, negative: 0, deferred: 0)
        }
        defer { lease.release() }
        try await refreshLatticeProviderRegistration(for: handle, scorer: scorer, now: clock)
        let storage = try openStorage(handle)
        let estate = try estate(for: handle)
        let derivations = DerivationStore(storage: storage)
        let estateID = handle.estateUUID.uuidString.lowercased()
        var upgrades: [String: ProviderUpgradeTicket] = [:]
        var upgradeSources: [Drawer] = []
        for ticket in try await prepareProviderUpgradeBatch(handle, taskID: LatticeSuggestionAdapter.taskID, limit: limit, now: clock) {
            guard let source = try await estate.getDrawers(ids: [ticket.workKey.sourceRevision.sourceID]).first,
                  LatticeSuggestionAdapter.workKey(sourceRevision: LatticeSuggestionAdapter.sourceRevision(estateID: estateID, source: source), policy: policy) == ticket.workKey else { continue }
            upgrades[source.id] = ticket; upgradeSources.append(source)
        }
        var cursor: String?; var scanned = 0; var worked = 0
        var scored = 0; var negative = 0; var deferred = 0; var waitingResource = 0; var waitingResourceReason: String?
        var gaveWay = false
        var items: [LatticeScoreItem] = []
        batch: while scanned < 4_096 && worked < limit {
            let upgradePage = !upgradeSources.isEmpty
            let page: [Drawer]
            if upgradePage { page = upgradeSources } else { page = try await estate.activeDrawersAfter(id: cursor, limit: min(256, 4_096 - scanned)) }
            upgradeSources.removeAll()
            guard !page.isEmpty else { break }
            if !upgradePage { cursor = page.last?.id }
            for source in page {
                if worked >= limit { break }
                scanned += 1
                if upgrades[source.id] != nil, items.contains(where: { $0.source.id == source.id }) { continue }
                guard LatticeSuggestionAdapter.eligible(adjectiveBitmap: source.adjectiveBitmap,
                    tombstoned: source.tombstonedAt != nil), !source.content.isEmpty else { deferred += 1; continue }
                let revision = LatticeSuggestionAdapter.sourceRevision(estateID: estateID, source: source)
                let work = LatticeSuggestionAdapter.workKey(sourceRevision: revision, policy: policy)
                guard work.identifiersAreASCII else { deferred += 1; continue }
                let upgrade = upgrades[source.id]
                let upgradeContext: PreferredWorkerContext?
                if let upgrade { upgradeContext = try await providerUpgradeContext(upgrade, for: handle) } else { upgradeContext = nil }
                if upgrade != nil && upgradeContext == nil { continue }
                let replacing: String?
                switch try await Self.acceptedStanding(work: work, source: source, derivations: derivations,
                                                       catalog: catalog, policy: policy) {
                case .invalid(let id): replacing = id
                case .readable where upgrade == nil: continue
                case .readable, .absent: replacing = nil
                }
                let workDigest = try work.digest()
                let prior = try await storage.rowStore.query(table: "derivation_results",
                    where: .eq(Column(table: "derivation_results", name: "work_key_digest"), .text(workDigest)),
                    orderBy: [], limit: nil, offset: nil)
                if upgrade == nil && prior.contains(where: { row in
                    if case let .text(outcome)? = row["outcome"] {
                        return outcome == DerivationOutcome.filteredNegative.rawValue || outcome == DerivationOutcome.unsupported.rawValue
                    }
                    return false
                }) { continue }
                worked += 1
                guard try await featurePreference(taskID: LatticeSuggestionAdapter.taskID, for: handle).enabled else {
                    deferred += 1; continue
                }
                let firstOwedAt: Int64
                if let upgrade { firstOwedAt = upgrade.firstOwedAt } else { firstOwedAt = try await workerFirstOwedAt(work: work, checkpoints: checkpoints, now: clock) }
                let coordination: PreferredWorkerContext?
                if upgrade != nil { coordination = upgradeContext } else { coordination = try await preferredWorkerContext(for: handle, taskID: LatticeSuggestionAdapter.taskID) }
                if let coordination {
                    guard coordination.configuration.language == catalog.language else { deferred += 1; continue }
                    let decision = try await coordination.admit(work: work, shapeIDs: [LatticeSuggestionAdapter.shapeID],
                        firstOwedAt: firstOwedAt, now: clock, packageID: scorer.packageID, recipeID: scorer.providerRecipeID, executionRequest: executionRequest)
                    guard decision.execution == .local else {
                        if decision.execution == .waitingResource { waitingResource += 1; waitingResourceReason = decision.reason }
                        deferred += 1; continue
                    }
                }
                let eligibility = try await localExecutionEligibility(for: handle, taskID: LatticeSuggestionAdapter.taskID, request: executionRequest)
                guard eligibility.runnable else { waitingResource += 1; waitingResourceReason = eligibility.reason; deferred += 1; continue }
                if executionRequest == .backgroundBatch, dutyCountGivesWay() { gaveWay = true; break batch }
                let score: LatticeScoreResult
                do {
                    score = try await scorer.score(request: .init(sourceRevision: try revision.digest(),
                    text: source.content, currentCode: source.udcCode, catalog: catalog,
                    keep: min(8, catalog.labels.count),
                    workBudget: min(catalog.labels.count, 32 * scorer.labelLimit)))
                    guard score.sourceRevision == (try revision.digest()),
                          score.catalogID == catalog.catalogID,
                          score.packageID == scorer.packageID,
                          score.providerRecipeID == scorer.providerRecipeID,
                          score.policyProfileID == scorer.policyProfileID else {
                        throw LatticeScoreError.invalidResult
                    }
                } catch {
                    if let upgrade { try await finishProviderUpgrade(upgrade, for: handle, state: .rejected, now: clock) }
                    throw error
                }
                items.append(.init(source: source, revision: revision, work: work, upgrade: upgrade, replacing: replacing,
                    firstOwedAt: firstOwedAt, localDeviceID: coordination?.configuration.localDeviceID ?? "local", score: score))
            }
        }
        for item in items {
            switch try await commitLatticeScoreItem(item, for: handle, catalog: catalog, policy: policy,
                                                    executionRequest: executionRequest, now: clock) {
            case .scored: scored += 1
            case .negative: negative += 1
            case .deferred: deferred += 1
            case .waitingResource(let reason): waitingResource += 1; waitingResourceReason = reason; deferred += 1
            }
        }
        return .init(scanned: scanned, scored: scored, negative: negative, deferred: deferred, waitingResource: waitingResource,
                     waitingResourceReason: waitingResourceReason,
                     outcomeBitmap: gaveWay ? LatticeScoreBatchReport.gaveWayBit : 0)
    }
}
