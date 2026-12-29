import Foundation
import LatticeLib
import PersistenceKit
import Testing
@testable import GeniusLocusKit

extension P15ProviderUpgradeTests {
    @Test func latticeScoreScorerErrorCommitsNothing() async throws {
        actor Calls {
            var count = 0
            func next() -> Int { count += 1; return count }
        }
        enum Mode { case ok, fail, mismatch }
        struct Scorer: LatticeScorer {
            let calls = Calls()
            let providerRecipeID: String
            let policyProfileID: String
            let mode: Mode
            let packageID = "filing-fixture"
            let supportedLanguages: Set<String> = ["en"]
            let labelLimit = 14
            let inputLimit = 4096
            func score(request: LatticeScoreRequest) async throws -> LatticeScoreResult {
                let second = await calls.next() == 2
                if second && mode == .fail { throw Failure.scorer }
                return LatticeScoreResult.validate(request: request, packageID: packageID,
                    providerRecipeID: second && mode == .mismatch ? "mismatched-filing" : providerRecipeID, policyProfileID: policyProfileID,
                    scores: [.init(code: "600", rawScore: 0.91, scoreKind: .sigmoid),
                             .init(code: "500", rawScore: 0.12, scoreKind: .sigmoid)],
                    coveredLabelIDs: request.catalog.labels.map(\.labelID), inputTruncated: false)
            }
        }
        enum Failure: Error { case scorer }
        for (name, mode) in [("scorer throws", Mode.fail), ("mismatched result", Mode.mismatch)] {
        let (kit, handle, storage, sources) = try await fixture()
        let old = Scorer(providerRecipeID: "old-filing", policyProfileID: "old-quality", mode: .ok)
        let new = Scorer(providerRecipeID: "new-filing", policyProfileID: "new-quality", mode: mode)
        let catalog = LatticeLabelCatalog(catalogID: "upgrade-filing", latticeDigest: String(repeating: "a", count: 64),
            language: "en", depth: 1, labels: [
                .init(code: "500", labelID: "fdc:500", descriptiveText: "Science", hierarchyPath: ["000", "500"]),
                .init(code: "600", labelID: "fdc:600", descriptiveText: "Technology", hierarchyPath: ["000", "600"])])
        let policy = LatticeScorePolicy(catalogID: catalog.catalogID, policyRevision: "filing-v1",
            qualityRanks: [old.policyProfileID: 1, new.policyProfileID: 2],
            minimumScoreByProfile: [old.policyProfileID: 0.85, new.policyProfileID: 0.85])
        _ = try await kit.runLatticeScoreBatch(handle, scorer: old, catalog: catalog, policy: policy, now: now)
        let works = sources.map { source in
            LatticeSuggestionAdapter.workKey(sourceRevision: LatticeSuggestionAdapter.sourceRevision(
                estateID: handle.estateUUID.uuidString.lowercased(), source: source), policy: policy)
        }
        let profiles = [old, new].enumerated().map { index, scorer in
            QualifiedWorkerProfile(taskID: "lattice-score", language: "en", shapeIDs: ["fdc.filing"],
                packageID: scorer.packageID, providerRecipeID: scorer.providerRecipeID, contractVersion: 1,
                qualityProfileID: scorer.policyProfileID, rank: index + 1)
        }
        try await kit.configurePreferredWorker(.init(localDeviceID: "local", language: "en", authorizedScopeRef: "scope",
            catalog: profiles, resourceClass: .desktop), for: handle)
        try await kit.setFeaturePreference(.init(taskID: "lattice-score", upgradePolicy: .init(
            mode: .selectedSources, workKeys: works, maximumSourcesPerBatch: 2)), for: handle, now: now)
        let tickets = try await kit.prepareProviderUpgradeBatch(handle, taskID: "lattice-score", limit: 2, now: clock)
        try #require(tickets.count == 2)
        let firstWork = tickets[0].workKey
        let digest = try firstWork.digest()
        let predicate = StoragePredicate.eq(Column(table: "derivation_results", name: "work_key_digest"), .text(digest))
        let beforeRows = try await storage.rowStore.query(table: "derivation_results", where: predicate,
            orderBy: [], limit: nil, offset: nil).count
        let before = try await DerivationStore(storage: storage).accepted(workKey: firstWork)
        try #require(before != nil)
        let queue = ProviderUpgradeStore(checkpoints: try await kit.factCheckpoints(handle))
        let firstState = try #require(await queue.ticket(id: tickets[0].id)).state
        switch mode {
        case .fail:
            await #expect(throws: Failure.scorer, "\(name)") {
                try await kit.runLatticeScoreBatch(handle, scorer: new, catalog: catalog, policy: policy, now: now)
            }
        case .mismatch:
            await #expect(throws: LatticeScoreError.invalidResult, "\(name)") {
                try await kit.runLatticeScoreBatch(handle, scorer: new, catalog: catalog, policy: policy, now: now)
            }
        case .ok: break
        }
        #expect(await new.calls.count == 2, "\(name)")
        #expect(try await storage.rowStore.query(table: "derivation_results", where: predicate,
            orderBy: [], limit: nil, offset: nil).count == beforeRows, "\(name)")
        #expect(try await DerivationStore(storage: storage).accepted(workKey: firstWork)?.resultID == before?.resultID, "\(name)")
        #expect(try await queue.ticket(id: tickets[1].id)?.state == .rejected, "\(name)")
        #expect(try await queue.ticket(id: tickets[0].id)?.state == firstState, "\(name)")
        try await kit.close(handle)
        }
    }
}
