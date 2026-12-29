import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

// Publication and identity inheritance read the same live set, part of R122ReaderAgreementTests.
extension R122ReaderAgreementTests {

    // MARK: - Publication and identity inheritance read the same live set

    @Test("state raw r: a stored fact at r is inactive for publication, so it does not retire a duplicate claim",
          arguments: [Int64(4), 15, 32])
    func publicationReadsUndeclaredAsInactive(_ raw: Int64) async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let store = try await DrawerStore(storage: storage, now: filedAt)
        let recipes = FactExtractorModelStore(storage: storage)
        try await recipes.upsert(FactExtractorModelRow(
            recipeID: "recipe-l8", providerID: "test-provider", modelID: "test-model",
            modelVersion: "r1", schemaVersion: "kgfact-extraction-v1",
            extractorKind: "closure", maximumInputCharacters: 16_384,
            maximumFactsPerSource: 16))
        _ = try await recipes.activate(recipeID: "recipe-l8")
        let sourceID = TestStorage.tid("r122-l8-source")
        let source = Drawer(id: sourceID, content: "Jack's birthday is June 20th.",
                            parentNodeId: TestStorage.tid("room-r122-l8"),
                            addedBy: "bilby", filedAt: filedAt,
                            embeddingModelID: "test-v1", udcCode: "001")
        try await store.addDrawer(source, now: filedAt)
        func claim(_ id: String) -> KGFact {
            KGFact(id: id, subject: "Jack", predicate: "birthday", object: "June 20th",
                   sourceDrawerID: sourceID, evidenceQuote: "Jack's birthday is June 20th",
                   extractionSchemaVersion: "kgfact-extraction-v1", filedAt: filedAt)
        }
        // The duplicate: a live row carrying the same claim under another id.
        try await store.addKGFact(claim("r122-l8-old"))
        // The stored fact the publication names by id, at the raw under test.
        try await fileFact(store, storage: storage, id: "r122-l8-stored", raw: raw, sourceDrawerID: sourceID)

        _ = try await store.publishExtractedFacts(
            sourceID: sourceID, expectedContent: source.content, recipeID: "recipe-l8",
            facts: [claim("r122-l8-stored")], now: filedAt)

        let duplicate = try #require(try await store.getKGFact(id: "r122-l8-old"))
        #expect(duplicate.adjectiveBitmap & 63 == 0,
                "state raw \(raw): the duplicate was retired, state now \(duplicate.adjectiveBitmap & 63)")
    }

    @Test("state raw r: identity inheritance lends a stored id only to a row in cluster A or withdrawn (18)",
          arguments: R122ReaderAgreementTests.liveRaws)
    func inheritanceLendsIdToCurrentlyBelievedAndWithdrawn(_ raw: Int64) {
        let row = StorageRow(values: [
            "id": .text("r122-l8-stored"), "subject": .text("Jack"), "predicate": .text("birthday"),
            "object": .text("June 20th"), "sourceDrawerID": .text("source"), "addedBy": .text("first-pass"),
            "foreignSourceKey": .text(""), "foreignRecordID": .text(""), "evidenceQuote": .text("quote"),
            "evidenceStart": .int(0), "evidenceEnd": .int(10), "evidenceStartUTF8Byte": .int(0),
            "evidenceEndUTF8Byte": .int(10), "sourceDigest": .text("digest"),
            "extractorProviderID": .text("p"), "extractorModelID": .text("first"),
            "extractorModelVersion": .text("1"), "extractionSchemaVersion": .text("v1"),
            "searchProjection": .text(""), "searchProjectionVersion": .text(""),
            "adjectiveBitmap": .bitmap(raw), "operationalBitmap": .bitmap(0), "provenanceBitmap": .bitmap(0),
            "template_bitmap": .bitmap(0), "filedAt": .timestamp(filedAt),
            "derivation_result_id": .text("result-1"),
        ])
        let minted = KGFact(id: "r122-l8-minted", subject: "Jack", predicate: "birthday", object: "June 20th",
                            sourceDrawerID: "source", addedBy: "distilled-fact-duty", evidenceQuote: "quote",
                            evidenceStart: 0, evidenceEnd: 10, evidenceStartUTF8Byte: 0, evidenceEndUTF8Byte: 10,
                            sourceDigest: "digest", extractorModelID: "second", extractionSchemaVersion: "v2",
                            filedAt: filedAt)
        let result = DrawerStore.assignStoredFactIdentities([minted], storedRows: [row],
                                                            boundIDs: ["r122-l8-stored"])
        // Cluster A and withdrawn (18) lend the stored id; an undeclared raw does not.
        let lends = Self.isCurrentlyBelieved(raw) || raw == 18
        #expect(result[0].id == (lends ? "r122-l8-stored" : "r122-l8-minted"),
                "state raw \(raw): identity \(result[0].id)")
    }

    @Test("state raw r: inheritStoredFactIdentities lends a bound stored fact's id to a re-derived claim iff r is 0-3 or withdrawn (18)",
          arguments: R122ReaderAgreementTests.liveRaws)
    func storedIdentityInheritanceFollowsTheLiveReading(_ raw: Int64) async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let store = try await DrawerStore(storage: storage, now: filedAt)
        try await storage.open(schema: FactDerivationBindingStore.schemaDeclaration)
        let text = "Jack's birthday is June 20th."
        let sourceID = TestStorage.tid("r122-l8i-source")
        let source = Drawer(id: sourceID, content: text,
                            parentNodeId: TestStorage.tid("room-r122-l8i"),
                            addedBy: "bilby", filedAt: filedAt,
                            embeddingModelID: "test-v1", udcCode: "001")
        try await store.addDrawer(source, now: filedAt)
        func claim(_ id: String, schemaVersion: String) -> KGFact {
            KGFact(id: id, subject: "Jack", predicate: "birthday", object: "June 20th",
                   sourceDrawerID: sourceID, evidenceQuote: "Jack's birthday is June 20th",
                   sourceDigest: FactDerivationBindingStore.digest(text),
                   extractionSchemaVersion: schemaVersion, filedAt: filedAt)
        }

        // The stored fact, bound to the work key the re-derivation names, then
        // moved to the raw under test.
        let stored = claim("r122-l8i-stored-\(raw)", schemaVersion: "v1")
        try await store.addKGFact(stored)
        let workKey = "r122-l8i-work-\(raw)"
        try await FactDerivationBindingStore.publish(
            context: FactDerivationPublicationContext(
                resultID: "r122-l8i-result-\(raw)", workKeyDigest: workKey,
                sourceRevisionDigest: "r122-l8i-revision-\(raw)",
                expectedContentKind: source.contentKind.rawValue),
            facts: [stored],
            source: FactDerivationSourceGuard(sourceID: sourceID, content: text,
                                              contentKind: source.contentKind.rawValue,
                                              adjectiveBitmap: 0, provenance: 0),
            rowStore: storage.rowStore)
        _ = try await storage.rowStore.update(
            table: "kg_facts",
            values: ["adjectiveBitmap": .bitmap(raw)],
            where: .eq(Column(table: "kg_facts", name: "id"), .text(stored.id)))

        // The re-derived claim: same source, digest, triple and quote, a new id.
        let minted = claim("r122-l8i-minted-\(raw)", schemaVersion: "v2")
        let inherited = try await store.inheritStoredFactIdentities(
            [minted], sourceID: sourceID, workKeyDigest: workKey)
        let lends = Self.isCurrentlyBelieved(raw) || raw == 18
        #expect(inherited.map(\.id) == [lends ? stored.id : minted.id],
                "state raw \(raw): identity \(inherited.map(\.id)), expected the \(lends ? "stored" : "minted") id")
    }
}
