import CryptoKit
import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

@Suite("Persistent fact attribution", .serialized, .scratchDirectory)
struct SourceAttributionFactTests {
    @Test func governingDateExcerptKeepsExactRangesAndRejectsAmbiguity() throws {
        let prefix = "前文🙂\n"
        let excerpt = "Date: 2026-08-01\nUtilisateur : J’ai couru hier."
        let source = prefix + excerpt
        let digest = SHA256.hash(data: Data(source.utf8)).map { String(format: "%02x", $0) }.joined()
        let span = KGSourceAttributionSpan(start: prefix.unicodeScalars.count, end: source.unicodeScalars.count,
            startUTF8Byte: prefix.utf8.count, endUTF8Byte: source.utf8.count)
        let proof = try #require(KGSourceAttributionProof.createInChunk(source: excerpt, quote: excerpt,
            speaker: "Utilisateur", sourceDigest: digest, chunkSpan: span))
        #expect(proof.evidenceSpan == span)
        #expect(proof.headerSpan.startUTF8Byte == prefix.utf8.count + "Date: 2026-08-01\n".utf8.count)
        #expect(proof.validatesSource(source, subject: "Utilisateur", evidence: excerpt))
        for bad in ["prose\nuser: I ran yesterday.", "Date: yesterday\nuser: I ran yesterday.",
            "Date: 2026-08-01\nDate: 2026-08-02\nuser: I ran yesterday.",
            "Date: 2026-08-01\nuser: one\nassistant: two", "Date: 2026-08-01\nuser:",
            "Date: 2026-08-01\nuser: one\nuser: two"] {
            let digest = SHA256.hash(data: Data(bad.utf8)).map { String(format: "%02x", $0) }.joined()
            #expect(KGSourceAttributionProof.createInChunk(source: bad, quote: bad, speaker: "user", sourceDigest: digest,
                chunkSpan: .init(start: 0, end: bad.unicodeScalars.count, startUTF8Byte: 0, endUTF8Byte: bad.utf8.count)) == nil)
        }
        #expect(KGSourceAttributionProof.createInChunk(source: excerpt, quote: excerpt, speaker: "assistant", sourceDigest: digest, chunkSpan: span) == nil)
    }

    @Test func frenchHeaderSpacingPreservesExactProofRangesAndGuards() throws {
        let quote = "Je préfère le thé."
        let prefix = "前文🙂\n"
        for spacing in [" ", "\u{00a0}", " \u{00a0}"] {
            let header = "Utilisateur" + spacing + ":"
            let chunk = header + " " + quote
            let source = prefix + chunk
            let digest = SHA256.hash(data: Data(source.utf8)).map { String(format: "%02x", $0) }.joined()
            let range = KGSourceAttributionSpan(start: prefix.unicodeScalars.count, end: source.unicodeScalars.count,
                startUTF8Byte: prefix.utf8.count, endUTF8Byte: source.utf8.count)
            let proof = try #require(KGSourceAttributionProof.createInChunk(source: chunk, quote: quote,
                speaker: "Utilisateur", sourceDigest: digest, chunkSpan: range))
            #expect(proof.headerSpan.start == prefix.unicodeScalars.count)
            #expect(proof.headerSpan.end == (prefix + header).unicodeScalars.count)
            #expect(proof.headerSpan.startUTF8Byte == prefix.utf8.count)
            #expect(proof.headerSpan.endUTF8Byte == (prefix + header).utf8.count)
            #expect(proof.validatesFact(source, subject: "Utilisateur", object: "thé", evidence: quote, attribution: "Utilisateur"))
            #expect(!proof.validatesFact(source, subject: "Jean", object: "thé", evidence: quote, attribution: "Utilisateur"))
            #expect(!proof.validatesFact(source, subject: "Utilisateur", object: "thé", evidence: quote, attribution: "assistant"))
            let restored = try JSONDecoder().decode(KGSourceAttributionProof.self, from: JSONEncoder().encode(proof))
            #expect(restored.validatesSource(source, subject: "Utilisateur", evidence: quote))
            let shortened = KGSourceAttributionProof(speaker: proof.speaker,
                headerSpan: KGSourceAttributionSpan(start: proof.headerSpan.start, end: proof.headerSpan.end - 1,
                    startUTF8Byte: proof.headerSpan.startUTF8Byte, endUTF8Byte: proof.headerSpan.endUTF8Byte - 1),
                evidenceSpan: proof.evidenceSpan, sourceDigest: digest)
            #expect(!shortened.validatesSource(source, subject: "Utilisateur", evidence: quote))
        }
        for header in [" Utilisateur :", "Utilisateur\t:", "Date :", "> Utilisateur :", "\"Utilisateur :"] {
            let source = header + " " + quote
            let digest = SHA256.hash(data: Data(source.utf8)).map { String(format: "%02x", $0) }.joined()
            #expect(KGSourceAttributionProof.createInChunk(source: source, quote: quote, speaker: "Utilisateur", sourceDigest: digest,
                chunkSpan: KGSourceAttributionSpan(start: 0, end: source.unicodeScalars.count, startUTF8Byte: 0, endUTF8Byte: source.utf8.count)) == nil)
        }
        let source = "Utilisateur : ancien\nAssistant\u{00a0}: " + quote
        let digest = SHA256.hash(data: Data(source.utf8)).map { String(format: "%02x", $0) }.joined()
        #expect(KGSourceAttributionProof.createInChunk(source: source, quote: quote, speaker: "Utilisateur", sourceDigest: digest,
            chunkSpan: KGSourceAttributionSpan(start: 0, end: source.unicodeScalars.count, startUTF8Byte: 0, endUTF8Byte: source.utf8.count)) == nil)
    }

    @Test func proofSurvivesSQLiteReopenAndTamperingRemovesFactFromPublicQuery() async throws {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        let owner = OwnerCredentials(ownerIdentifier: "proof-fixture")
        let estate = try await Estate.create(storage: storage, owner: owner, now: TestInstant.now)
        try await storage.open(schema: FactCanonicalValueStore.schemaDeclaration)
        let quote = "Consider stretching daily."
        let source = "assistant: " + String(repeating: "context ", count: 100) + "\n" + quote
        let drawer = try await estate.capture(CaptureFrame(content: source, channel: .typed, room: "proof",
            latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "fixture", embeddingModelID: "fixture"), now: Date(timeIntervalSince1970: 1_700_000_000))
        let digest = SHA256.hash(data: Data(source.utf8)).map { String(format: "%02x", $0) }.joined()
        let proof = try #require(KGSourceAttributionProof.createInChunk(source: source, quote: quote,
            speaker: "assistant", sourceDigest: digest, chunkSpan: .init(start: 0, end: source.unicodeScalars.count,
                startUTF8Byte: 0, endUTF8Byte: source.utf8.count)))
        let fact = KGFact(id: "proof-fact", subject: "assistant", predicate: "recommended", object: "stretching daily",
            sourceDrawerID: drawer.id, addedBy: "fixture", evidenceQuote: quote,
            evidenceStart: proof.evidenceSpan.start, evidenceEnd: proof.evidenceSpan.end,
            evidenceStartUTF8Byte: proof.evidenceSpan.startUTF8Byte, evidenceEndUTF8Byte: proof.evidenceSpan.endUTF8Byte,
            sourceDigest: digest, extractorProviderID: "fixture", extractorModelID: "fixture",
            extractorModelVersion: "1", extractionSchemaVersion: "proof-fixture", filedAt: Date())
        try await estate.store.addKGFact(fact)
        func value(_ proof: KGSourceAttributionProof) -> KGFactCanonicalValue {
            KGFactCanonicalValue(catalogID: "fact-shapes-development-v1", catalogDigest: "fixture", shapeID: "assistant_info",
                predicateID: "recommended", valueType: .text, normalizedValue: "stretching daily", temporalPrecision: nil,
                assertionKind: .asserted, polarity: .positive, modality: .factual, attribution: nil,
                payloadVersion: 2, sourceAttributionProof: proof)
        }
        try await FactCanonicalValueStore.insert(value(proof), factID: fact.id, rowStore: storage.rowStore)
        let query = FactQuery(catalogID: "fact-shapes-development-v1", predicateIDs: ["recommended"], scope: .sourceIDs([drawer.id]), limit: 10)
        #expect(try await estate.queryFacts(query).facts.count == 1)
        await storage.close()
        let reopenedStorage = TestStorage.sqlite(url)
        let reopened = try await Estate.open(storage: reopenedStorage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: TestInstant.now)
        try await reopenedStorage.open(schema: FactCanonicalValueStore.schemaDeclaration)
        let page = try await reopened.queryFacts(query)
        #expect(page.facts.count == 1)
        #expect(page.facts.first?.canonicalValue.sourceAttributionProof == proof)
        let forged = KGSourceAttributionProof(speaker: "user", headerSpan: proof.headerSpan,
            evidenceSpan: proof.evidenceSpan, sourceDigest: proof.sourceDigest)
        try await FactCanonicalValueStore.insert(value(forged), factID: fact.id, rowStore: reopenedStorage.rowStore)
        #expect(try await reopened.queryFacts(query).facts.isEmpty)
        await reopenedStorage.close()
    }
}
