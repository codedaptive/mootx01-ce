import FactExtractionKit
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@_spi(Testing) @testable import GeniusLocusKit

@Suite("Canonical facts through the GLK consumer", .serialized)
struct P11FactQueryConsumerTests {
    private let now = Date(timeIntervalSince1970: 1_800_000_000)

    private func open() async throws -> (GeniusLocusKit, EstateHandle, InMemoryStorage) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "p11-fact-query-consumer")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.permitFactExtractionForTesting(for: handle, now: now)
        return (kit, handle, storage)
    }

    private func capture(_ kit: GeniusLocusKit, _ handle: EstateHandle, _ text: String,
                         lineageID: UUID = UUID(), sensitivity: AdjectiveSensitivity = .normal,
                         eventTime: Date = Date(timeIntervalSince1970: 1_800_000_000)) async throws -> Drawer {
        try await kit.capture(handle, CaptureFrame(content: text, channel: .typed,
            room: "p11-fact-query", latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "p11-fixture", embeddingModelID: "p11-fixture-v1",
            sensitivity: sensitivity, lineageID: lineageID, eventTime: eventTime), now: eventTime)
    }

    @Test func scopedCoverageContinuesPastMissingChunkAndRetainsEligibility() async throws {
        let (kit, handle, storage) = try await open()
        let source = try await capture(kit, handle, "Jacke works at Acme.")
        let removed = try await capture(kit, handle, "Lee works at Northstar.")
        _ = try await storage.rowStore.update(table: "drawers", values: ["tombstonedAt": .timestamp(now)],
            where: .eq(Column(table: "drawers", name: "id"), .text(removed.id)))
        _ = try await capture(kit, handle, "Unrelated works at Elsewhere.")
        // The source is stored under the lowercase spelling of its id, as a Rust
        // peer writes it; the scope names it in Swift's uppercase spelling.
        let lower = source.id.lowercased()
        try #require(lower != source.id)
        _ = try await storage.rowStore.update(table: "drawers", values: ["id": .text(lower)],
            where: .eq(Column(table: "drawers", name: "id"), .text(source.id)))
        let missing = (0..<256).map { "!missing-\($0)" }
        // The second scope lists 257 ids, which would split the two spellings
        // across 256-id chunks without deduplication: the source counts once.
        for scope in [missing + [source.id, source.id, removed.id], Array(missing.dropLast()) + [source.id, lower]] {
            let coverage = try await kit.factQueryCoverage(FactQuery(catalogID: FactShapeCatalog.catalogID,
                predicateIDs: ["works_at"], scope: .sourceIDs(scope), limit: 10), in: handle)
            #expect(coverage.eligibleSources == 1)
            #expect(coverage.deferred == 1)
            #expect(!coverage.complete)
        }
        let empty = try await kit.factQueryCoverage(FactQuery(catalogID: FactShapeCatalog.catalogID,
            predicateIDs: ["works_at"], scope: .sourceIDs([]), limit: 10), in: handle)
        #expect(empty.eligibleSources == 0 && empty.complete)
        try await kit.close(handle)
    }

    @Test func mixedResultSavesQueryableSurvivorAndPersistsDiagnostics() async throws {
        let (kit, handle, _) = try await open()
        _ = try await kit.activateFactExtractor(P11DutyExtractor(), recipeID: "mixed", for: handle)
        let source = try await capture(kit, handle, "Jacke works at Acme. Lee's birthday is February 30, 1988.")
        let batch = try await kit.runFactExtractionBatch(handle, limit: 1, now: now)
        #expect(batch.completedSources == 1 && batch.factsFiled == 1)
        #expect(batch.candidatesRejected == 1)
        let accepted = try await kit.acceptedFactDerivation(handle, sourceID: source.id)
        #expect(accepted?.outcome == .completeWithResults)
        let page = try await kit.queryFacts(FactQuery(catalogID: FactShapeCatalog.catalogID, predicateIDs: ["works_at", "birthday_on"],
            scope: .sourceIDs([source.id]), limit: 10), in: handle)
        #expect(page.facts.count == 1)
        #expect(page.facts.first?.fact.predicate == "works_at")
        #expect(page.facts.first?.canonicalValue.normalizedValue == "Acme")
        let counts = try await kit.acceptedFactRejectionReasonCounts(handle, sourceID: source.id)
        #expect(counts == ["invalidCalendarValue": 1])
        try await kit.close(handle)
    }

    @Test func allBadResultNeverPublishesCompleteEmpty() async throws {
        let (kit, handle, _) = try await open()
        _ = try await kit.activateFactExtractor(P11DutyExtractor(), recipeID: "all-bad", for: handle)
        let source = try await capture(kit, handle, "Lee's birthday is February 30, 1988.")
        let batch = try await kit.runFactExtractionBatch(handle, limit: 1, now: now)
        #expect(batch.rejectedSources == 1 && batch.completedSources == 0 && batch.factsFiled == 0)
        let accepted = try await kit.acceptedFactDerivation(handle, sourceID: source.id)
        #expect(accepted == nil)
        let page = try await kit.queryFacts(FactQuery(catalogID: FactShapeCatalog.catalogID, predicateIDs: ["works_at", "birthday_on"],
            scope: .sourceIDs([source.id]), limit: 10), in: handle)
        #expect(page.facts.isEmpty && page.coverage.completedEmpty == 0)
        try await kit.close(handle)
    }

    @Test func rejectedTypedUpgradeRetainsAcceptedFactsAndDiagnostics() async throws {
        let (kit, handle, _) = try await open()
        let old = P11DutyExtractor(), new = P11DutyExtractor(modelID: "rejected-upgrade", rejectAll: true)
        _ = try await kit.activateFactExtractor(old, recipeID: "mixed", for: handle)
        let source = try await capture(kit, handle, "Jacke works at Acme. Lee's birthday is February 30, 1988.")
        _ = try await kit.runFactExtractionBatch(handle, limit: 1, now: now)
        let beforeValue = try await kit.acceptedFactDerivation(handle, sourceID: source.id)
        let before = try #require(beforeValue)
        // Activation folds a shaped extractor's capabilities into its recipe.
        let targetRecipe = GeniusLocusKit.factWorkflowRecipe("reject", spec: new.spec,
            capabilities: new.shapeCapabilities())
        let profiles = [QualifiedWorkerProfile(taskID: "fact-extraction", language: "en", shapeIDs: Set(FactShapeCatalog.shapes.map(\.id)),
            packageID: before.packageID, providerRecipeID: before.providerRecipeID, contractVersion: 1,
            qualityProfileID: before.qualityProfileID, rank: 1),
            QualifiedWorkerProfile(taskID: "fact-extraction", language: "en", shapeIDs: Set(FactShapeCatalog.shapes.map(\.id)),
            packageID: "rejected-upgrade@1", providerRecipeID: targetRecipe, contractVersion: 1,
            qualityProfileID: "rejected-upgrade-profile", rank: 2)]
        try await kit.configurePreferredWorker(.init(localDeviceID: "local", language: "en", authorizedScopeRef: "scope",
            catalog: profiles, resourceClass: .desktop), for: handle)
        try await kit.setFeaturePreference(.init(taskID: "fact-extraction",
            upgradePolicy: .init(mode: .selectedSources, workKeys: [before.workKey])), for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        _ = try await kit.activateFactExtractor(new, recipeID: "reject", for: handle)
        let rejected = try await kit.runFactExtractionBatch(handle, limit: 1, now: now)
        #expect(rejected.rejectedSources == 1)
        let after = try await kit.acceptedFactDerivation(handle, sourceID: source.id)
        #expect(after?.resultID == before.resultID)
        let page = try await kit.queryFacts(FactQuery(catalogID: FactShapeCatalog.catalogID, predicateIDs: ["works_at", "birthday_on"],
            scope: .sourceIDs([source.id]), limit: 10), in: handle)
        #expect(page.facts.count == 1 && page.facts.first?.fact.object == "Acme")
        let counts = try await kit.acceptedFactRejectionReasonCounts(handle, sourceID: source.id)
        #expect(counts == ["invalidCalendarValue": 1])
        try await kit.close(handle)
    }

    @Test func oldTypedMetadataDefaultsEmptyAndReasonVocabularyIsBounded() throws {
        let progress = try JSONDecoder().decode(TypedFactProgress.self,
            from: Data(#"{"candidates":[],"coveredRanges":[],"qualifiedExcludedShapes":{}}"#.utf8))
        let artifact = try JSONDecoder().decode(TypedFactArtifact.self,
            from: Data(#"{"facts":[],"canonicalValues":{}}"#.utf8))
        #expect(progress.rejectionReasonCounts == nil && artifact.rejectionReasonCounts == nil)
        var diagnosed = progress
        diagnosed.rejectionReasonCounts = ["invalidCalendarValue": 1]
        let encoded = try JSONEncoder().encode(diagnosed)
        let restored = try JSONDecoder().decode(TypedFactProgress.self, from: encoded)
        #expect(restored.rejectionReasonCounts == ["invalidCalendarValue": 1])
        #expect(FactRejectionDiagnostics.code("canonical_InvalidCalendarValue") == "invalidCalendarValue")
        #expect(FactRejectionDiagnostics.code("arbitrary source text") == "other")
    }

    @Test("accepted canonical facts and source history are queryable with reported work coverage")
    func publishedFactsHistoryAndCoverage() async throws {
        let (kit, handle, storage) = try await open()
        let extractor = P11DutyExtractor()
        _ = try await kit.activateFactExtractor(extractor, recipeID: "p11-canonical-duty-v1", for: handle)

        let workLineage = UUID(uuidString: "11000000-0000-4000-8000-000000000011")!
        let old = try await capture(kit, handle, "Jacke works at Northstar.", lineageID: workLineage)
        #expect(try await kit.runFactExtractionBatch(handle, limit: 1, now: now).factsFiled == 1)
        #expect(try await kit.acceptedFactDerivation(handle, sourceID: old.id)?.outcome == .completeWithResults)
        try await kit.mutate(handle, .init(rowID: old.id, kind: .supersede), now: now)
        let current = try await capture(kit, handle, "Jacke works at Acme.", lineageID: workLineage,
            sensitivity: .elevated, eventTime: now.addingTimeInterval(2))
        #expect(try await kit.runFactExtractionBatch(handle, limit: 1, now: now).factsFiled == 1)

        let birthday = try await capture(kit, handle, "Jack's birthday is June 20.")
        #expect(try await kit.runFactExtractionBatch(handle, limit: 1, now: now).factsFiled == 1)
        let empty = try await capture(kit, handle, "Hello there.")
        #expect(try await kit.runFactExtractionBatch(handle, limit: 1, now: now).completedSources == 1)
        let rejected = try await capture(kit, handle, "Lee's birthday is February 30, 1988.")
        #expect(try await kit.runFactExtractionBatch(handle, limit: 1, now: now).rejectedSources == 1)
        let deferred = try await capture(kit, handle, "Jacke has a work anniversary on May 1.")

        let birthdayPage = try await kit.queryFacts(FactQuery(catalogID: FactShapeCatalog.catalogID,
            shapeID: "birthday", predicateIDs: ["birthday_on"], limit: 10), in: handle)
        #expect(birthdayPage.facts.map { $0.canonicalValue.normalizedValue } == ["--06-20"])
        #expect(birthdayPage.facts.first?.canonicalValue.temporalPrecision == .monthDay)
        #expect(birthdayPage.facts.first?.fact.evidenceQuote == "Jack's birthday is June 20.")
        #expect(birthdayPage.facts.first?.fact.sourceDrawerID == birthday.id)

        let workPage = try await kit.queryFacts(FactQuery(catalogID: FactShapeCatalog.catalogID,
            shapeID: "work", predicateIDs: ["works_at"], subject: "Jacke",
            sourceStates: [.current, .superseded], limit: 10), in: handle)
        #expect(Set(workPage.facts.map { $0.fact.object }) == ["Acme", "Northstar"])
        #expect(workPage.facts.first { $0.fact.object == "Acme" }?.source.currentState == .current)
        let oldRecord = try #require(workPage.facts.first { $0.fact.object == "Northstar" })
        #expect(oldRecord.fact.predicate == "works_at")
        #expect(oldRecord.source.currentState == .superseded)
        #expect(oldRecord.source.visibleSuccessorIDs == [current.id])

        let coverage = workPage.coverage
        #expect(coverage.completedWithFacts >= 2)
        #expect(coverage.completedEmpty >= 1)
        #expect(coverage.rejected >= 1)
        #expect(coverage.deferred >= 1)
        #expect(coverage.filteredNegative == 0, "extract-all does not synthesize a filtered-negative disposition")
        #expect(!coverage.complete)
        #expect(empty.id != deferred.id && rejected.id != deferred.id)

        let estate = try await kit.estate(for: handle)
        // The current sibling is above the caller's .normal unlock: skipped
        // and counted, never named (LOCUSKIT_SPEC § B-8c).
        let expunge = try await estate.expunge(rowID: old.id, reason: "P11 canonical fact scrub",
            confirmation: true, sensitivityCeiling: .normal, now: now.addingTimeInterval(1))
        #expect(expunge.skippedAboveUnlock == 1)
        #expect(expunge.refusedSiblingIDs.isEmpty)
        #expect(!expunge.scrubbedIDs.contains(current.id))
        let oldFactIDs = workPage.facts.filter { $0.source.sourceID == old.id }.map { $0.fact.id }
        let canonicalAfterExpunge = try await FactCanonicalValueStore.values(
            factIDs: oldFactIDs, rowStore: storage.rowStore)
        #expect(canonicalAfterExpunge.isEmpty)
        let oldOnly = try await kit.queryFacts(FactQuery(catalogID: FactShapeCatalog.catalogID,
            shapeID: "work", predicateIDs: ["works_at"], subject: "Jacke", scope: .sourceIDs([old.id]),
            sourceStates: [.current, .superseded], limit: 10), in: handle)
        #expect(oldOnly.facts.isEmpty)
        let survivingSibling = try await kit.queryFacts(FactQuery(catalogID: FactShapeCatalog.catalogID,
            shapeID: "work", predicateIDs: ["works_at"], subject: "Jacke", scope: .sourceIDs([current.id]),
            sourceStates: [.current, .superseded], limit: 10), in: handle)
        #expect(survivingSibling.facts.count == 1 && survivingSibling.facts[0].fact.object == "Acme")
        try await kit.close(handle)
    }

    /// A self-selecting extractor gets every owed source's first-chunk
    /// request before the per-source loop (the same request the loop then
    /// extracts), and the prefetch ends once the loop is done.
    /// Rust twin: `a_stage_ordered_extractor_gets_the_batchs_requests_first`.
    @Test("a stage-ordered extractor gets the batch's requests first")
    func stageOrderedExtractorGetsTheBatchsRequestsFirst() async throws {
        let (kit, handle, _) = try await open()
        let extractor = P11PrefetchingExtractor()
        _ = try await kit.activateFactExtractor(extractor, recipeID: "prefetch", for: handle)
        for text in ["Jacke works at Acme.", "Jacke works at Northstar."] { _ = try await capture(kit, handle, text) }
        let batch = try await kit.runFactExtractionBatch(handle, limit: 2, now: now)
        #expect(batch.completedSources == 2)
        let log = await extractor.log
        #expect(log.count == 5, "\(log)")
        guard log.count == 5 else { return }
        #expect(log[..<2].allSatisfy { $0.hasPrefix("prefetch ") } && log[2..<4].allSatisfy { $0.hasPrefix("extract ") }, "\(log)")
        #expect(log[4] == "end")
        #expect(log[..<2].map { $0.dropFirst("prefetch ".count) }.sorted() == log[2..<4].map { $0.dropFirst("extract ".count) }.sorted())
    }
}
