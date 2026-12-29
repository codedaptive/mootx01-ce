// P03FactPublicationTests+ReadVisibility.swift
// P03FactPublicationTests: rejection, source rewrites, legacy storage and corpus backing (suite declared in P03FactPublicationTests.swift).

import CorpusKit
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
@_spi(Testing) @testable import GeniusLocusKit
import SubstrateTypes

extension P03FactPublicationTests {
    @Test("rejected extraction leaves no accepted result pointer or canonical fact")
    func rejectedExtractionDoesNotPublish() async throws {
        let (kit, handle, _) = try await openEstate("p03-rejected-publication")
        let sourceText = "The weather is calm today."
        let source = try await capture(kit, handle, sourceText)
        let model = spec("p03-rejected")
        let extractor = ClosureFactExtractor(spec: model) { request in
            FactExtractionResponse(sourceDigest: "wrong-source-digest",
                providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion,
                candidates: [FactCandidate(subject: "Weather", predicate: "state", object: "calm",
                    evidenceQuote: sourceText, confidence: 0.9)])
        }
        _ = try await kit.activateFactExtractor(extractor, recipeID: "p03-rejected-recipe", for: handle)
        let report = try await kit.runFactExtractionBatch(handle, now: now)
        #expect(report.factsFiled == 0)
        #expect(try await kit.acceptedFactDerivation(handle, sourceID: source.id) == nil)
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.allKGFacts().filter { $0.sourceDrawerID == source.id }.isEmpty)
    }

    @Test("source rewrites and deletion hide bound facts at read time")
    func sourceRewriteAndDeletionHideBoundFacts() async throws {
        let (kit, handle, storage) = try await openEstate("p03-source-lifecycle")
        let firstText = "Avery lives in Madison."
        let secondText = "Riley works in Toronto."
        let first = try await capture(kit, handle, firstText)
        let second = try await capture(kit, handle, secondText)
        let model = spec("p03-lifecycle")
        let extractor = ClosureFactExtractor(spec: model) { request in
            let isFirst = request.sourceText == firstText
            let subject = isFirst ? "Avery" : "Riley"
            let predicate = isFirst ? "lives-in" : "works-in"
            let object = isFirst ? "Madison" : "Toronto"
            return FactExtractionResponse(sourceDigest: request.sourceDigest,
                providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion,
                candidates: [FactCandidate(subject: subject, predicate: predicate, object: object,
                    evidenceQuote: request.sourceText, confidence: 0.96)])
        }
        _ = try await kit.activateFactExtractor(extractor, recipeID: "p03-lifecycle-recipe", for: handle)
        #expect(try await kit.runFactExtractionBatch(handle, now: now).completedSources == 2)
        let estate = try await kit.estate(for: handle)
        let facts = try await estate.allKGFacts()
        #expect(facts.filter { $0.sourceDrawerID == first.id || $0.sourceDrawerID == second.id }.count == 2)

        try await storage.transaction(isolation: .serializable) { transaction in
            _ = try await transaction.rowStore.update(table: "drawers", values: ["content": .text(firstText + " Updated.")],
                where: .eq(Column(table: "drawers", name: "id"), .text(first.id)))
            _ = try await transaction.rowStore.update(table: "drawers", values: ["tombstonedAt": .timestamp(now)],
                where: .eq(Column(table: "drawers", name: "id"), .text(second.id)))
        }
        let store = try await DrawerStore(storage: storage, now: now)
        #expect(try await store.filterAcceptedFactDerivations(facts).filter {
            $0.sourceDrawerID == first.id || $0.sourceDrawerID == second.id
        }.isEmpty)
    }

    @Test("an unchanged superseded source keeps its accepted fact in historical reads")
    func supersededUnchangedSourceRemainsHistorical() async throws {
        let (kit, handle, storage) = try await openEstate("p03-superseded-history")
        let sourceText = "Morgan studied biology at Northlake University."
        let source = try await capture(kit, handle, sourceText)
        let model = spec("p03-superseded")
        let extractor = ClosureFactExtractor(spec: model) { request in
            FactExtractionResponse(sourceDigest: request.sourceDigest,
                providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion,
                candidates: [FactCandidate(subject: "Morgan", predicate: "studied", object: "biology",
                    evidenceQuote: sourceText, confidence: 0.95)])
        }
        _ = try await kit.activateFactExtractor(extractor, recipeID: "p03-superseded-recipe", for: handle)
        #expect(try await kit.runFactExtractionBatch(handle, now: now).factsFiled == 1)
        let estate = try await kit.estate(for: handle)
        let facts = try await estate.allKGFacts()
        let original = try #require(facts.first { $0.sourceDrawerID == source.id })

        try await storage.transaction(isolation: .serializable) { transaction in
            _ = try await transaction.rowStore.update(table: "drawers",
                values: ["adjectiveBitmap": .bitmap(Int64(State.superseded.rawValue))],
                where: .eq(Column(table: "drawers", name: "id"), .text(source.id)))
        }
        let store = try await DrawerStore(storage: storage, now: now)
        let historical = try await store.filterAcceptedFactDerivations([original])
        #expect(historical.map(\.id) == [original.id])
    }

    @Test("frozen pre-P03 Locus storage keeps legacy facts readable without invented acceptance")
    func frozenLegacyStorageRemainsReadableWithoutAcceptance() async throws {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("p03-frozen-legacy-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let credentials = OwnerCredentials(ownerIdentifier: "p03-frozen-legacy")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: directory.appendingPathComponent("legacy.sqlite")), encryptionConfig: .plaintext))
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: now)
        let locus = try await DrawerStore(storage: storage, now: now)
        let legacy = KGFact(id: "p03-legacy-manual-fact", subject: "Paris", predicate: "capital-of",
            object: "France", sourceDrawerID: "", addedBy: "human", filedAt: now)
        try await locus.addKGFact(legacy)

        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: credentials,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), frozen: true, now: now)
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.allKGFacts().contains { $0.id == legacy.id })
        #expect(try await kit.acceptedFactDerivation(handle, sourceID: "no-p03-source") == nil)
    }

    @Test("separate corpus backing keeps P03 acceptance tables on canonical source storage")
    func separateCorpusBackingKeepsDerivationSchemasOnSourceStorage() async throws {
        let kit = GeniusLocusKit()
        let sourceStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let corpusStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "p03-separate-source-storage")
        // The backing is a never-opened InMemory store: passed without a token,
        // provision classifies it and finds it new.
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(sourceStorage),
            storage: sourceStorage, corpusStorage: EstateBackingStorage(storage: corpusStorage, newDatabase: nil),
            owner: owner,
            params: EstateProvisionParams(estateName: "P03 Separate Source", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "P03", syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: now)
        try await kit.permitFactExtractionForTesting(for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))

        #expect(try await sourceStorage.currentSchemaVersion(for: "GeniusLocusKitDerivations")
            == DerivationStore.schemaDeclaration.version)
        #expect(try await sourceStorage.currentSchemaVersion(for: "LocusKitFactDerivations") == 1)
        #expect(try await corpusStorage.currentSchemaVersion(for: "GeniusLocusKitDerivations") == 0)
        #expect(try await corpusStorage.currentSchemaVersion(for: "LocusKitFactDerivations") == 0)

        let sourceText = "Jack's birthday is June 20th."
        let source = try await capture(kit, handle, sourceText)
        let model = spec("p03-separate-storage")
        let extractor = ClosureFactExtractor(spec: model) { request in
            FactExtractionResponse(sourceDigest: request.sourceDigest,
                providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion,
                candidates: [FactCandidate(subject: "Jack", predicate: "birthday", object: "June 20th",
                    evidenceQuote: sourceText, confidence: 0.97)])
        }
        _ = try await kit.activateFactExtractor(extractor, recipeID: "p03-separate-storage-recipe", for: handle)
        let report = try await kit.runFactExtractionBatch(handle, now: now)
        #expect(report.factsFiled == 1)
        #expect(try await kit.acceptedFactDerivation(handle, sourceID: source.id)?.outcome == .completeWithResults)
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.allKGFacts().contains { $0.sourceDrawerID == source.id && $0.subject == "Jack" })
    }
}
