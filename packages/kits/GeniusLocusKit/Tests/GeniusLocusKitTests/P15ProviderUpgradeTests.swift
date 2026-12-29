import Foundation
import Testing
import FactExtractionKit
import LocusKit
import LatticeLib
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import FactExtractionKitProviders
@_spi(Testing) @testable import GeniusLocusKit

private actor UpgradeCalls { var count = 0; func call() { count += 1 } }
@Suite("P15 bounded provider upgrades", .serialized)
struct P15ProviderUpgradeTests {
    let now = Date(timeIntervalSince1970: 1_700_000_000)
    let clock: Int64 = 1_700_000_000_000
    func spec(_ model: String) -> FactExtractorModelSpec {
        .init(providerID: "fixture", modelID: model, modelVersion: "1", schemaVersion: "kgfact-extraction-v1",
            extractorKind: .specializedModel, maximumInputCharacters: 16000, maximumFactsPerSource: 8)
    }
    private func extractor(_ model: String, calls: UpgradeCalls, reject: Bool = false) -> ClosureFactExtractor {
        let spec = spec(model)
        return ClosureFactExtractor(spec: spec) { request in
            await calls.call()
            if reject { throw FactExtractionError.invalidRequest("rejected upgrade fixture") }
            return .init(sourceDigest: request.sourceDigest, providerID: spec.providerID, modelID: spec.modelID,
                modelVersion: spec.modelVersion, schemaVersion: spec.schemaVersion, candidates: [
                    .init(subject: request.sourceText.hasPrefix("Jill") ? "Jill" : "Jack", predicate: "likes", object: "tea",
                        evidenceQuote: request.sourceText, confidence: 0.99, assertionKind: .asserted)])
        }
    }
    func fixture() async throws -> (GeniusLocusKit, EstateHandle, InMemoryStorage, [Drawer]) {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "upgrade-fixture")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.permitFactExtractionForTesting(for: handle, now: now)
        var sources: [Drawer] = []
        for text in ["Jack likes tea.", "Jill likes tea."] {
            sources.append(try await kit.capture(handle, CaptureFrame(content: text, channel: .typed, room: "facts",
                latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "test", embeddingModelID: "test-v1", eventTime: now), now: now.addingTimeInterval(TimeInterval(sources.count))))
        }
        return (kit, handle, storage, sources)
    }
    func configure(_ kit: GeniusLocusKit, _ handle: EstateHandle, works: [WorkKey], rank: Int = 2) async throws {
        let old = spec("old"), new = spec("new")
        let catalog = [QualifiedWorkerProfile(taskID: "fact-extraction", language: "en", shapeIDs: ["legacy.extract_all"],
            packageID: "old@1", providerRecipeID: GeniusLocusKit.factWorkflowRecipe("old", spec: old), contractVersion: 1,
            qualityProfileID: FactDerivationAdapter.qualityProfileID(old), rank: 1),
            QualifiedWorkerProfile(taskID: "fact-extraction", language: "en", shapeIDs: ["legacy.extract_all"],
            packageID: "new@1", providerRecipeID: GeniusLocusKit.factWorkflowRecipe("new", spec: new), contractVersion: 1,
            qualityProfileID: "qualified-upgrade", rank: rank)]
        try await kit.configurePreferredWorker(.init(localDeviceID: "local", language: "en", authorizedScopeRef: "scope",
            catalog: catalog, resourceClass: .desktop), for: handle)
        try await kit.setFeaturePreference(.init(taskID: "fact-extraction",
            upgradePolicy: .init(mode: .selectedSources, workKeys: works, maximumSourcesPerBatch: 1)), for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
    }
    @Test func selectedSourceReplacesOnlyAfterAcceptedAndNeverReplays() async throws {
        let (kit, handle, storage, sources) = try await fixture()
        let old = UpgradeCalls(), new = UpgradeCalls()
        _ = try await kit.activateFactExtractor(extractor("old", calls: old), recipeID: "old", for: handle)
        _ = try await kit.runFactExtractionBatch(handle, now: now)
        let work = FactDerivationAdapter.workKey(estateID: handle.estateUUID.uuidString.lowercased(), source: sources[0])
        let derivations = DerivationStore(storage: storage)
        let beforeOptional = try await derivations.accepted(workKey: work)
        let before = try #require(beforeOptional)
        let oldFacts = try await kit.recallKGFacts(handle)
        #expect(oldFacts.count == 2)
        try await configure(kit, handle, works: [work])
        let cleared = try await kit.activateFactExtractor(extractor("new", calls: new), recipeID: "new", for: handle)
        #expect(cleared == 0)
        let tickets = try await kit.prepareProviderUpgradeBatch(handle, taskID: "fact-extraction", limit: 32, now: clock)
        #expect(tickets.count == 1)
        let waitingFacts = try await kit.recallKGFacts(handle)
        #expect(Set(waitingFacts.map { $0.id }) == Set(oldFacts.map { $0.id }))
        let pendingAccepted = try await derivations.accepted(workKey: work)
        #expect(pendingAccepted?.resultID == before.resultID)
        let paid = try await kit.runFactExtractionBatch(handle, limit: 32, now: now)
        #expect(paid.completedSources == 1)
        _ = try await kit.runFactExtractionBatch(handle, limit: 32, now: now)
        let calls = await new.count
        #expect(calls == 1)
        let accepted = try await derivations.accepted(workKey: work)
        #expect(accepted?.qualityProfileID == "qualified-upgrade")
        let visible = try await kit.recallKGFacts(handle)
        #expect(visible.count == 2)
        #expect(visible.contains { $0.sourceDrawerID == sources[1].id && $0.extractorModelID == "old" })
        let owed = try await kit.providerUpgradeOwedCount(handle, taskID: "fact-extraction")
        #expect(owed == 0)
        try await kit.close(handle)
    }
    /// The duty's deferral order, shared by both ports (Swift sets it; Rust
    /// twin `a_source_at_its_partial_pass_bound_defers_before_the_upgrade_step`):
    /// a source at its partial-pass bound is deferred before the upgrade step,
    /// so a settled upgrade checkpoint at the bound leaves its ticket pending
    /// rather than finishing it rejected, and the new provider is not invoked.
    @Test func aSourceAtItsPartialPassBoundDefersBeforeTheUpgradeStep() async throws {
        let (kit, handle, _, sources) = try await fixture()
        _ = try await kit.activateFactExtractor(extractor("old", calls: UpgradeCalls()), recipeID: "old", for: handle)
        _ = try await kit.runFactExtractionBatch(handle, now: now)
        let work = FactDerivationAdapter.workKey(estateID: handle.estateUUID.uuidString.lowercased(), source: sources[0])
        try await configure(kit, handle, works: [work])
        let calls = UpgradeCalls()
        _ = try await kit.activateFactExtractor(extractor("new", calls: calls), recipeID: "new", for: handle)
        let ticket = try #require(try await kit.prepareProviderUpgradeBatch(handle, taskID: "fact-extraction", limit: 32, now: clock).first)
        // The upgrade's checkpoint: settled (rejected) and at the partial-pass bound.
        var state = FactExtractionProgress(sourceID: sources[0].id, sourceDigest: GeniusLocusKit.factSourceDigest(sources[0].content),
            recipeID: try #require(await kit.factExtractorRecipeIDs[handle]), contentKind: sources[0].contentKind.rawValue,
            maximumCharacters: spec("new").maximumInputCharacters)
        state.outcome = .rejected; state.partialPasses = 2
        let checkpoints = try QueueCheckpointStore(queue: try #require(await kit.dreamingQueues[handle]))
        #expect(try await checkpoints.compareAndSwap(id: GeniusLocusKit.factWorkID("upgrade:" + ticket.id),
            stream: GeniusLocusKit.factWorkStream, expected: nil, payload: JSONEncoder().encode(state),
            stamp: HLC(physicalTime: 0, logicalCount: 0, nodeID: 0)))
        #expect(try await kit.providerUpgradeOwedCount(handle, taskID: "fact-extraction") == 1)
        let report = try await kit.runFactExtractionBatch(handle, limit: 32, now: now)
        #expect(report.deferredSources >= 1)
        #expect(await calls.count == 0)
        #expect(try await kit.providerUpgradeOwedCount(handle, taskID: "fact-extraction") == 1,
            "the partial-pass deferral comes first, so the upgrade ticket stays pending")
        try await kit.close(handle)
    }

    @Test func rejectedReplacementRetainsQueryableOldFactsAndTerminalTicket() async throws {
        let (kit, handle, storage, sources) = try await fixture()
        _ = try await kit.activateFactExtractor(extractor("old", calls: UpgradeCalls()), recipeID: "old", for: handle)
        _ = try await kit.runFactExtractionBatch(handle, now: now)
        let work = FactDerivationAdapter.workKey(estateID: handle.estateUUID.uuidString.lowercased(), source: sources[0])
        let before = try await DerivationStore(storage: storage).accepted(workKey: work)
        let oldFacts = try await kit.recallKGFacts(handle)
        try await configure(kit, handle, works: [work])
        let calls = UpgradeCalls()
        _ = try await kit.activateFactExtractor(extractor("new", calls: calls, reject: true), recipeID: "new", for: handle)
        _ = try await kit.runFactExtractionBatch(handle, now: now)
        _ = try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(3600))
        let count = await calls.count
        #expect(count == 1)
        let after = try await DerivationStore(storage: storage).accepted(workKey: work)
        #expect(after?.resultID == before?.resultID)
        let visible = try await kit.recallKGFacts(handle)
        #expect(Set(visible.map { $0.id }) == Set(oldFacts.map { $0.id }))
        let owed = try await kit.providerUpgradeOwedCount(handle, taskID: "fact-extraction")
        #expect(owed == 0)
        try await kit.close(handle)
    }
    @Test func equalQualityDisableAndExactRevisionConsentDoNotInvoke() async throws {
        let (kit, handle, _, sources) = try await fixture()
        _ = try await kit.activateFactExtractor(extractor("old", calls: UpgradeCalls()), recipeID: "old", for: handle)
        _ = try await kit.runFactExtractionBatch(handle, now: now)
        let work = FactDerivationAdapter.workKey(estateID: handle.estateUUID.uuidString.lowercased(), source: sources[0])
        try await configure(kit, handle, works: [work], rank: 1)
        let calls = UpgradeCalls()
        _ = try await kit.activateFactExtractor(extractor("new", calls: calls), recipeID: "new", for: handle)
        _ = try await kit.runFactExtractionBatch(handle, now: now)
        try await configure(kit, handle, works: [work])
        try await kit.setFeaturePreference(.init(taskID: "fact-extraction",
            upgradePolicy: .init(mode: .selectedSources, workKeys: [work])), for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        try await kit.setFactExtractionEnabled(false, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        _ = try await kit.runFactExtractionBatch(handle, now: now)
        let count = await calls.count
        #expect(count == 0)
        let foreign = WorkKey(sourceRevision: .init(estateID: "foreign", sourceID: sources[0].id,
            contentDigest: work.sourceRevision.contentDigest, contextRevision: work.sourceRevision.contextRevision),
            taskID: work.taskID, semanticRecipeID: work.semanticRecipeID, catalogID: work.catalogID, targetPolicyRevision: work.targetPolicyRevision)
        #expect(throws: (any Error).self) { try ProviderUpgradePolicy(mode: .selectedSources, workKeys: [foreign]).validate(taskID: work.taskID, estateID: handle.estateUUID.uuidString.lowercased()) }
        try await kit.close(handle)
    }
    @Test func oldPreferenceDefaultsDisabledAndPolicyRejectsUnboundedOrDuplicateWork() throws {
        let old = try JSONDecoder().decode(FeaturePreference.self, from: Data(#"{"taskId":"fact-extraction","enabled":true}"#.utf8))
        #expect(old.upgradePolicy.mode == .disabled)
        let work = WorkKey(sourceRevision: .init(estateID: "estate", sourceID: "source", contentDigest: "digest", contextRevision: "context"),
            taskID: "fact-extraction", semanticRecipeID: "recipe", catalogID: "catalog", targetPolicyRevision: "policy")
        #expect(throws: (any Error).self) { try ProviderUpgradePolicy(mode: .selectedSources, workKeys: [work, work]).validate(taskID: work.taskID, estateID: "estate") }
        #expect(throws: (any Error).self) { try ProviderUpgradePolicy(mode: .selectedSources, workKeys: [work], maximumSourcesPerBatch: 33).validate(taskID: work.taskID, estateID: "estate") }
        let roundTrip = try JSONDecoder().decode(FeaturePreference.self, from: JSONEncoder().encode(FeaturePreference(taskID: work.taskID,
            upgradePolicy: .init(mode: .selectedSources, workKeys: [work]))))
        #expect(roundTrip.upgradePolicy.workKeys == [work])
    }
}

private struct UpgradeFilingScorer: LatticeScorer {
    let calls = UpgradeCalls()
    let packageID = "filing-fixture"
    let providerRecipeID: String
    let policyProfileID: String
    let supportedLanguages: Set<String> = ["en"]
    let labelLimit = 14
    let inputLimit = 4096
    func score(request: LatticeScoreRequest) async throws -> LatticeScoreResult {
        await calls.call()
        return LatticeScoreResult.validate(request: request, packageID: packageID, providerRecipeID: providerRecipeID,
            policyProfileID: policyProfileID, scores: [.init(code: "600", rawScore: 0.91, scoreKind: .sigmoid),
                .init(code: "500", rawScore: 0.12, scoreKind: .sigmoid)],
            coveredLabelIDs: request.catalog.labels.map { $0.labelID }, inputTruncated: false)
    }
}
extension P15ProviderUpgradeTests {
    @Test func filingDutyConsumesOnlySelectedUpgradeAndPreservesReviewUntilReplacement() async throws {
        let (kit, handle, _, sources) = try await fixture()
        let old = UpgradeFilingScorer(providerRecipeID: "old-filing", policyProfileID: "old-filing-quality")
        let new = UpgradeFilingScorer(providerRecipeID: "new-filing", policyProfileID: "new-filing-quality")
        let catalog = LatticeLabelCatalog(catalogID: "upgrade-filing", latticeDigest: String(repeating: "a", count: 64), language: "en", depth: 1,
            labels: [.init(code: "500", labelID: "fdc:500", descriptiveText: "Science", hierarchyPath: ["000", "500"]),
                .init(code: "600", labelID: "fdc:600", descriptiveText: "Technology", hierarchyPath: ["000", "600"])])
        let policy = LatticeScorePolicy(catalogID: catalog.catalogID, policyRevision: "filing-v1",
            qualityRanks: [old.policyProfileID: 1, new.policyProfileID: 2], minimumScoreByProfile: [old.policyProfileID: 0.85, new.policyProfileID: 0.85])
        _ = try await kit.runLatticeScoreBatch(handle, scorer: old, catalog: catalog, policy: policy, now: now)
        let before = try await kit.reviewLatticeScores(handle, sourceIDs: sources.map { $0.id }, catalog: catalog, policy: policy)
        #expect(before.count == 2)
        let work = LatticeSuggestionAdapter.workKey(sourceRevision: LatticeSuggestionAdapter.sourceRevision(estateID: handle.estateUUID.uuidString.lowercased(), source: sources[0]), policy: policy)
        let profiles = [old, new].enumerated().map { index, scorer in QualifiedWorkerProfile(taskID: "lattice-score", language: "en",
            shapeIDs: ["fdc.filing"], packageID: scorer.packageID, providerRecipeID: scorer.providerRecipeID, contractVersion: 1,
            qualityProfileID: scorer.policyProfileID, rank: index + 1) }
        try await kit.configurePreferredWorker(.init(localDeviceID: "local", language: "en", authorizedScopeRef: "scope",
            catalog: profiles, resourceClass: .desktop), for: handle)
        try await kit.setFeaturePreference(.init(taskID: "lattice-score", upgradePolicy: .init(mode: .selectedSources, workKeys: [work])), for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        let waiting = try await kit.reviewLatticeScores(handle, sourceIDs: sources.map { $0.id }, catalog: catalog, policy: policy)
        #expect(Set(waiting.map { $0.resultID }) == Set(before.map { $0.resultID }))
        let paid = try await kit.runLatticeScoreBatch(handle, scorer: new, catalog: catalog, policy: policy, now: now)
        #expect(paid.scored == 1)
        _ = try await kit.runLatticeScoreBatch(handle, scorer: new, catalog: catalog, policy: policy, now: now)
        let count = await new.calls.count
        #expect(count == 1)
        let after = try await kit.reviewLatticeScores(handle, sourceIDs: sources.map { $0.id }, catalog: catalog, policy: policy)
        #expect(after.count == 2)
        #expect(after.first { $0.sourceID == sources[1].id }?.resultID == before.first { $0.sourceID == sources[1].id }?.resultID)
        let owed = try await kit.providerUpgradeOwedCount(handle, taskID: "lattice-score")
        #expect(owed == 0)
        try await kit.close(handle)
    }

    /// A selected typed work key under a typed revision this build does not
    /// file (a pre-2S21j Rust estate's `...:qualified-exclusions-v3`, which a
    /// synced selection can name) is stale, as a key for edited content is:
    /// it is not current, so it is neither owed nor prepared. The same
    /// selection under the current typed revision, and the legacy key, are current. Rust twin: `a_selection_under_a_retired_typed_revision_is_not_owed`.
    @Test(arguments: [("fact-catalog-v1:" + FactShapeCatalog.digest + ":qualified-exclusions-v3", false),
                      (FactDerivationAdapter.typedTargetPolicyRevision, true)])
    func selectionUnderARetiredTypedRevisionIsNotOwed(revision: String, current: Bool) async throws {
        let (kit, handle, storage, sources) = try await fixture()
        let typed = FactDerivationAdapter.typedWorkKey(estateID: handle.estateUUID.uuidString.lowercased(), source: sources[0])
        let work = WorkKey(sourceRevision: typed.sourceRevision, taskID: typed.taskID, semanticRecipeID: typed.semanticRecipeID,
                           catalogID: typed.catalogID, targetPolicyRevision: revision)
        let shapes = FactShapeCatalog.shapes.map(\.id)
        let n = sources[0].content.utf8.count
        let old = spec("old")
        let result = try DerivationResult(workKey: work, producerDeviceID: "local", packageID: "old@1",
            providerRecipeID: GeniusLocusKit.factWorkflowRecipe("old", spec: old),
            qualityProfileID: FactDerivationAdapter.qualityProfileID(old), outcome: .completeEmpty,
            coverage: DerivationCoverage(requestedShapeIDs: shapes, coveredRangesByShape: Dictionary(uniqueKeysWithValues: shapes.map {
                ($0, [SourceByteRange(start: 0, end: n)]) }), complete: true),
            artifactRefs: [], createdAt: clock)
        let derivations = DerivationStore(storage: storage)
        try await derivations.stage(result)
        let snapshot = DerivationSourceSnapshot(revision: work.sourceRevision, text: sources[0].content)
        let policy = DerivationAcceptancePolicy(taskID: work.taskID, semanticRecipeID: work.semanticRecipeID,
            catalogID: work.catalogID, targetPolicyRevision: work.targetPolicyRevision, qualityRanks: [result.qualityProfileID: 1])
        let prepared = try #require(try await derivations.prepare(resultID: result.resultID, source: snapshot, policy: policy).prepared)
        let disposition = try await storage.transaction(isolation: .serializable) { transaction in
            try await DerivationStore.commit(prepared, currentSource: snapshot, rowStore: transaction.rowStore)
        }
        #expect(disposition == .accepted)
        try await configure(kit, handle, works: [work])
        #expect(try await kit.providerUpgradeSourceIsCurrent(work, for: handle) == current, "\(revision)")
        if !current {
            #expect(try await kit.providerUpgradeOwedCount(handle, taskID: "fact-extraction") == 0, "\(revision)")
            #expect(try await kit.prepareProviderUpgradeBatch(handle, taskID: "fact-extraction", limit: 32, now: clock).isEmpty,
                    "\(revision)")
        }
        let legacy = FactDerivationAdapter.workKey(estateID: handle.estateUUID.uuidString.lowercased(), source: sources[0])
        #expect(try await kit.providerUpgradeSourceIsCurrent(legacy, for: handle))
    }
}
