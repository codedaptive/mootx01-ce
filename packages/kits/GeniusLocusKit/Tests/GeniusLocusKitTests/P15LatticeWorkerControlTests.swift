import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LatticeLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import SubstrateTypes
@testable import GeniusLocusKit

private actor FilingCalls { var count = 0; func call() { count += 1 } }

private struct ScriptedFilingScorer: LatticeScorer {
    let calls = FilingCalls()
    let packageID = "shared-classifier-package"
    let providerRecipeID = "filing-recipe-v1"
    let policyProfileID = "qualified-filing-en-v1"
    let supportedLanguages: Set<String> = ["en"]
    let labelLimit = 14
    let inputLimit = 4_096
    func score(request: LatticeScoreRequest) async throws -> LatticeScoreResult {
        await calls.call()
        return LatticeScoreResult.validate(request: request, packageID: packageID,
            providerRecipeID: providerRecipeID, policyProfileID: policyProfileID,
            scores: [.init(code: "600", rawScore: 0.91, scoreKind: .sigmoid),
                .init(code: "500", rawScore: 0.12, scoreKind: .sigmoid)],
            coveredLabelIDs: request.catalog.labels.map(\.labelID), inputTruncated: false)
    }
}

@Suite("P15 learned filing worker controls", .serialized)
struct P15LatticeWorkerControlTests {
    let now = Date(timeIntervalSince1970: 1_700_000_000)
    func fixture() async throws -> (GeniusLocusKit, EstateHandle, LatticeLabelCatalog, LatticeScorePolicy) {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "p10-filing-owner")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        let catalog = LatticeLabelCatalog(catalogID: "p10-test-fdc-catalog",
            latticeDigest: String(repeating: "a", count: 64), language: "en", depth: 1,
            labels: [.init(code: "500", labelID: "fdc:500", descriptiveText: "Science", hierarchyPath: ["000", "500"]),
                .init(code: "600", labelID: "fdc:600", descriptiveText: "Technology", hierarchyPath: ["000", "600"])])
        let policy = LatticeScorePolicy(catalogID: catalog.catalogID, policyRevision: "filing-v1",
            qualityRanks: ["qualified-filing-en-v1": 1],
            minimumScoreByProfile: ["qualified-filing-en-v1": 0.85])
        return (kit, handle, catalog, policy)
    }

    func capture(_ kit: GeniusLocusKit, _ handle: EstateHandle, text: String = "A circuit analysis note.") async throws {
        _ = try await kit.capture(handle, CaptureFrame(content: text, channel: .typed, room: "p15-filing",
            latticeAnchor: LatticeAnchor(udcCode: "500"), addedBy: "test", embeddingModelID: "test-v1", eventTime: now), now: now)
    }
    func configure(_ kit: GeniusLocusKit, _ handle: EstateHandle, device: String) async throws {
        let scorer = ScriptedFilingScorer()
        let profile = QualifiedWorkerProfile(taskID: "lattice-score", language: "en", shapeIDs: ["fdc.filing"],
            packageID: scorer.packageID, providerRecipeID: scorer.providerRecipeID, contractVersion: 1,
            qualityProfileID: scorer.policyProfileID, rank: 1)
        try await kit.configurePreferredWorker(.init(localDeviceID: device, language: "en", authorizedScopeRef: "scope",
            catalog: [profile], resourceClass: device == "phone" ? .mobile : .desktop), for: handle)
    }
    func advertiseDesktop(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws {
        let clock = EpochMillis.from(now)
        let scorer = ScriptedFilingScorer()
        try await kit.registerProvider(.init(id: "00000000-0000-4000-8000-000000000002", deviceID: "desktop",
            taskID: "lattice-score", packageID: scorer.packageID, providerRecipeID: scorer.providerRecipeID,
            contractVersion: 1, qualityProfileID: scorer.policyProfileID, languageSet: ["en"], shapeIDs: ["fdc.filing"],
            authorizedScopeRef: "scope", resourceClass: .desktop, readiness: .lazyReady, issuedAt: clock,
            expiresAt: clock + 86_400_000, recordRevision: HLC(physicalTime: clock, logicalCount: 0, nodeID: 0)),
            for: handle, now: clock)
    }
    /// An accepted lattice result whose
    /// artifact fails validation never settles its source. `storedKind` /
    /// `storedBytes` stand in for what an earlier build accepted: an
    /// `fdc-score.v1` artifact (the kind alone refuses it), or a malformed one
    /// under the current kind. It is staged and accepted as that build did
    /// (its own validator, here one that accepts) under a profile that
    /// outranks the scorer's, so plain `commit` would retain it: the source is
    /// owed and not offered for review, the worker scores it once more, and
    /// the new result replaces the old pointer through `commitReplacingInvalid`;
    /// after that the source is settled. Rust twin:
    /// `p15_lattice_worker_control_tests::an_accepted_v1_artifact_is_rescored` and
    /// `an_accepted_malformed_artifact_is_rescored`.
    @Test(arguments: ["v1", "malformed"])
    func invalidAcceptedArtifactIsRescored(stored: String) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "p10-filing-owner")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        let (_, _, catalog, base) = try await fixture()
        // The stored result's profile ranks 5, the scorer's 1.
        var ranks = base.qualityRanks; ranks["stored-filing-profile"] = 5
        let policy = LatticeScorePolicy(catalogID: base.catalogID, policyRevision: base.policyRevision,
            qualityRanks: ranks, minimumScoreByProfile: base.minimumScoreByProfile)
        let source = try await kit.capture(handle, CaptureFrame(content: "A circuit analysis note.", channel: .typed,
            room: "p15-filing", latticeAnchor: LatticeAnchor(udcCode: "500"), addedBy: "test",
            embeddingModelID: "test-v1", eventTime: now), now: now)
        let revision = LatticeSuggestionAdapter.sourceRevision(estateID: handle.estateUUID.uuidString.lowercased(), source: source)
        let work = LatticeSuggestionAdapter.workKey(sourceRevision: revision, policy: policy)
        let scorer = ScriptedFilingScorer()
        let score = try await scorer.score(request: .init(sourceRevision: try revision.digest(), text: source.content,
            currentCode: source.udcCode, catalog: catalog, keep: 2, workBudget: 2))
        let (kind, bytes) = stored == "v1"
            ? ("fdc-score.v1", try DerivationIdentity.canonicalData(score))
            : (LatticeSuggestionAdapter.artifactKind, Data(#"{"scores":[]}"#.utf8))
        let ref = DerivationArtifactRef(artifactID: LatticeSuggestionAdapter.artifactID, kind: kind,
            digest: DerivationIdentity.rawDigest(bytes), byteCount: bytes.count)
        let old = try DerivationResult(workKey: work, producerDeviceID: "local", packageID: score.packageID,
            providerRecipeID: score.providerRecipeID, qualityProfileID: "stored-filing-profile", outcome: .completeWithResults,
            coverage: DerivationCoverage(requestedShapeIDs: [LatticeSuggestionAdapter.shapeID],
                coveredRangesByShape: [LatticeSuggestionAdapter.shapeID: [.init(start: 0, end: source.content.utf8.count)]],
                complete: true),
            artifactRefs: [ref], createdAt: EpochMillis.from(now) - 1)
        let derivations = DerivationStore(storage: storage)
        try await derivations.stage(old)
        try await derivations.stagePart(.init(resultID: old.resultID, artifactID: ref.artifactID, partIndex: 0, bytes: bytes))
        let snapshot = DerivationSourceSnapshot(revision: revision, text: source.content)
        let acceptance = DerivationAcceptancePolicy(taskID: LatticeSuggestionAdapter.taskID,
            semanticRecipeID: LatticeSuggestionAdapter.semanticRecipeID, catalogID: policy.catalogID,
            targetPolicyRevision: policy.policyRevision, qualityRanks: policy.qualityRanks)
        let prepared = try #require(try await derivations.prepare(resultID: old.resultID, source: snapshot,
            policy: acceptance, validateArtifacts: { _, _, _ in true }).prepared)
        let committed = try await storage.transaction(isolation: .serializable) { transaction in
            try await DerivationStore.commit(prepared, currentSource: snapshot, rowStore: transaction.rowStore)
        }
        #expect(committed == .accepted)
        // Owed, not offered for review.
        try await kit.activateLatticeScorer(.init(scorer: ScriptedFilingScorer(), catalog: catalog, policy: policy), for: handle)
        #expect(try await kit.latticeScoreOwedCount(handle) == 1, "\(stored)")
        #expect(try await kit.reviewLatticeScores(handle, sourceIDs: [source.id], catalog: catalog, policy: policy).isEmpty)
        // Re-scored once, and the new result replaces the pointer.
        let report = try await kit.runLatticeScoreBatch(handle, scorer: scorer, catalog: catalog, policy: policy, now: now)
        #expect(report.scored == 1, "\(stored)")
        #expect(await scorer.calls.count == 2)
        let accepted = try #require(try await derivations.accepted(workKey: work))
        #expect(accepted.resultID != old.resultID)
        #expect(accepted.artifactRefs.first?.kind == "fdc-score.v2")
        let suggestions = try await kit.reviewLatticeScores(handle, sourceIDs: [source.id], catalog: catalog, policy: policy)
        #expect(suggestions.map(\.resultID) == [accepted.resultID])
        // Settled: not owed, not scored again.
        #expect(try await kit.latticeScoreOwedCount(handle) == 0)
        _ = try await kit.runLatticeScoreBatch(handle, scorer: scorer, catalog: catalog, policy: policy, now: now)
        #expect(await scorer.calls.count == 2)
        try await kit.close(handle)
    }

    @Test func disableWithoutCatalogPreventsScorerInvocation() async throws {
        let (kit, handle, catalog, policy) = try await fixture()
        try await capture(kit, handle)
        let scorer = ScriptedFilingScorer()
        try await kit.setFeaturePreference(.init(taskID: "lattice-score", enabled: false), for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        _ = try await kit.runLatticeScoreBatch(handle, scorer: scorer, catalog: catalog, policy: policy, now: now)
        #expect(await scorer.calls.count == 0)
        try await kit.setFeaturePreference(.init(taskID: "lattice-score"), for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        let paid = try await kit.runLatticeScoreBatch(handle, scorer: scorer, catalog: catalog, policy: policy, now: now)
        #expect(paid.scored == 1 && paid.deferred == 0)
        #expect(await scorer.calls.count == 1)
        try await kit.close(handle)
    }
    @Test func autoDeferAndPersistedWaitFallbackControlPhoneInvocations() async throws {
        let (kit, handle, catalog, policy) = try await fixture()
        try await capture(kit, handle)
        try await configure(kit, handle, device: "phone")
        try await advertiseDesktop(kit, handle)
        let phone = ScriptedFilingScorer()
        let auto = try await kit.runLatticeScoreBatch(handle, scorer: phone, catalog: catalog, policy: policy, now: now)
        #expect(auto.deferred == 1 && auto.scored == 0)
        try await kit.setDeviceExecutionPreference(.init(deviceID: "phone", taskID: "lattice-score", mode: .deferToPartner,
            localBudget: .mobile, remoteWaitMillis: 1_000, fallback: .remainDeferred), for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        let later = now.addingTimeInterval(2)
        let held = try await kit.runLatticeScoreBatch(handle, scorer: phone, catalog: catalog, policy: policy, now: later)
        #expect(held.deferred == 1)
        #expect(await phone.calls.count == 0)
        try await kit.setDeviceExecutionPreference(.init(deviceID: "phone", taskID: "lattice-score", mode: .deferToPartner,
            localBudget: .mobile, remoteWaitMillis: 1_000, fallback: .localAfterWait), for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        let paid = try await kit.runLatticeScoreBatch(handle, scorer: phone, catalog: catalog, policy: policy, now: later)
        #expect(paid.scored == 1)
        _ = try await kit.runLatticeScoreBatch(handle, scorer: phone, catalog: catalog, policy: policy, now: later)
        #expect(await phone.calls.count == 1)
        try await kit.close(handle)
    }
    @Test func desktopConsumesWorkOnceAndLocalOverrideIsSourceBound() async throws {
        let (kit, handle, catalog, policy) = try await fixture()
        try await capture(kit, handle)
        try await configure(kit, handle, device: "phone")
        try await advertiseDesktop(kit, handle)
        let phone = ScriptedFilingScorer(), desktop = ScriptedFilingScorer()
        _ = try await kit.runLatticeScoreBatch(handle, scorer: phone, catalog: catalog, policy: policy, now: now)
        try await configure(kit, handle, device: "desktop")
        let desktopPaid = try await kit.runLatticeScoreBatch(handle, scorer: desktop, catalog: catalog, policy: policy, now: now)
        #expect(desktopPaid.scored == 1)
        #expect(await phone.calls.count == 0)
        #expect(await desktop.calls.count == 1)
        try await configure(kit, handle, device: "phone")
        try await capture(kit, handle, text: "A second circuit note.")
        try await kit.setDeviceExecutionPreference(.init(deviceID: "phone", taskID: "lattice-score", mode: .local, localBudget: .mobile), for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        let phonePaid = try await kit.runLatticeScoreBatch(handle, scorer: phone, catalog: catalog, policy: policy, now: now)
        #expect(phonePaid.scored == 1)
        _ = try await kit.runLatticeScoreBatch(handle, scorer: phone, catalog: catalog, policy: policy, now: now)
        #expect(await phone.calls.count == 1)
        #expect(await desktop.calls.count == 1)
        try await kit.close(handle)
    }
}
