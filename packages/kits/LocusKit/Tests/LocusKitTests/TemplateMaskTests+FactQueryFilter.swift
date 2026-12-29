// TemplateMaskTests+FactQueryFilter.swift
// FactQuery.templateMask and FactQuery.reviewState through Estate.queryFacts: the filters and their page cursors.
import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

extension TemplateMaskTests {

    // MARK: - FactQuery.templateMask

    private struct Seeded { let estate: Estate; let url: URL; let ids: [String: String] }

    /// Three accepted facts on three sources: an occupation template fact
    /// (bit 9), a birthday template fact (bit 2), both canonical payload
    /// version 3, and a plain payload-version-1 fact with no template.
    /// `provisional` names the rows stored with `isProvisional` set; their
    /// payloads carry confidence 0.9 and finder confidence 0.75.
    private func seed(provisional: Set<String> = []) async throws -> Seeded {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        let estate = try await Estate.create(storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "template-mask"), now: TestInstant.now)
        try await storage.open(schema: FactCanonicalValueStore.schemaDeclaration)
        let rows: [(key: String, text: String, subject: String, predicate: String, object: String,
                    shape: String, bit: Int?, template: String?)] = [
            ("occupation", "Ann works at Acme.", "ann", "works_at", "acme", "work", 9, "occupation"),
            ("birthday", "Ann's birthday is June 14.", "ann", "birthday_on", "june 14", "birthday", 2, "birthday"),
            ("plain", "Ann lives in Oslo.", "ann", "lives_in", "oslo", "residence", nil, nil),
        ]
        var ids: [String: String] = [:]
        for row in rows {
            let drawer = try await estate.capture(CaptureFrame(content: row.text, channel: .typed,
                room: "mask-\(row.key)", latticeAnchor: LatticeAnchor(udcCode: "004"),
                addedBy: "mask-fixture", embeddingModelID: "mask-test"), now: Self.filedAt)
            let factID = "mask-\(row.key)"
            ids[row.key] = factID
            let digest = SHA256.hash(data: Data(row.text.utf8)).map { String(format: "%02x", $0) }.joined()
            try await estate.store.addKGFact(KGFact(id: factID, subject: row.subject, predicate: row.predicate,
                object: row.object, sourceDrawerID: drawer.id, addedBy: "mask-fixture",
                evidenceQuote: row.text, evidenceStart: 0, evidenceEnd: row.text.unicodeScalars.count,
                evidenceStartUTF8Byte: 0, evidenceEndUTF8Byte: row.text.utf8.count, sourceDigest: digest,
                extractorProviderID: "fixture", extractorModelID: "fixture", extractorModelVersion: "1",
                extractionSchemaVersion: "mask-v1",
                operationalBitmap: provisional.contains(row.key) ? KGFact.provisionalMask : 0,
                templateBitmap: row.bit.flatMap { KGFact.templateBitmap(forBits: [$0]) } ?? 0,
                filedAt: Self.filedAt))
            let payload = row.template.map {
                KGFactTemplatePayload(template: $0, variant: nil, parent: "Test", fields: ["subject": "Ann"],
                    conversationDate: nil, speaker: nil, sourceRowID: "r#0", libraryDigest: "d", bit: row.bit,
                    confidence: provisional.contains(row.key) ? 0.9 : nil,
                    finderConfidence: provisional.contains(row.key) ? 0.75 : nil)
            }
            try await FactCanonicalValueStore.insert(KGFactCanonicalValue(
                catalogID: "fact-shapes-development-v1",
                catalogDigest: "900f625b178df6bdc6268a4fc066ab50ef2ff6d6acc69ec19e95ded1b4f989ec",
                shapeID: row.shape, predicateID: row.predicate, valueType: .text, normalizedValue: row.object,
                temporalPrecision: nil, assertionKind: .asserted, polarity: .positive, modality: .factual,
                attribution: nil, payloadVersion: payload == nil ? 1 : 3, templatePayload: payload),
                factID: factID, rowStore: storage.rowStore)
        }
        return Seeded(estate: estate, url: url, ids: ids)
    }

    private func query(_ mask: Int64?, limit: Int = 16, cursor: String? = nil) -> FactQuery {
        FactQuery(catalogID: "fact-shapes-development-v1", predicateIDs: ["works_at", "birthday_on", "lives_in"],
            limit: limit, cursor: cursor, templateMask: mask)
    }

    @Test("template facts enumerate and the mask admits any-of bits only")
    func templateMaskFilter() async throws {
        let seeded = try await seed()
        // No mask: payload-version-3 template facts enumerate beside the plain fact.
        let all = try await seeded.estate.queryFacts(query(nil))
        #expect(Set(all.facts.map(\.fact.id)) == Set(seeded.ids.values))
        let occupation = try await seeded.estate.queryFacts(query(1 << 9))
        #expect(occupation.facts.map(\.fact.id) == [seeded.ids["occupation"]!])
        #expect(occupation.facts.first?.fact.templateBits == [9])
        let either = try await seeded.estate.queryFacts(query((1 << 9) | (1 << 2)))
        #expect(Set(either.facts.map(\.fact.id)) == [seeded.ids["occupation"]!, seeded.ids["birthday"]!])
        #expect(try await seeded.estate.queryFacts(query(1 << 30)).facts.isEmpty)
        for bad: Int64 in [0, -1] {
            await #expect(throws: FactQueryError.self) { try await seeded.estate.queryFacts(query(bad)) }
        }
    }

    @Test("the review state filters on the provisional bit, binds the cursor, and follows an accept")
    func reviewStateFilter() async throws {
        let seeded = try await seed(provisional: ["occupation", "birthday"])
        func review(_ state: KGFactReviewState?, limit: Int = 16, cursor: String? = nil) -> FactQuery {
            FactQuery(catalogID: "fact-shapes-development-v1", predicateIDs: ["works_at", "birthday_on", "lives_in"],
                limit: limit, cursor: cursor, reviewState: state)
        }
        #expect(try await seeded.estate.queryFacts(review(nil)).facts.count == 3)
        let provisional = try await seeded.estate.queryFacts(review(.provisional))
        #expect(Set(provisional.facts.map(\.fact.id)) == [seeded.ids["occupation"]!, seeded.ids["birthday"]!])
        let allProvisional = provisional.facts.allSatisfy { $0.fact.isProvisional }
        #expect(allProvisional)
        // The stored payload keeps both confidences.
        let payload = try #require(provisional.facts.first?.canonicalValue.templatePayload)
        #expect(payload.confidence == 0.9 && payload.finderConfidence == 0.75)
        #expect(try await seeded.estate.queryFacts(review(.accepted)).facts.map(\.fact.id) == [seeded.ids["plain"]!])
        let first = try await seeded.estate.queryFacts(review(.provisional, limit: 1))
        let cursor = try #require(first.nextCursor)
        do {
            _ = try await seeded.estate.queryFacts(review(.accepted, limit: 1, cursor: cursor))
            Issue.record("a changed review state must invalidate the page cursor")
        } catch FactQueryError.invalidCursor { }
        try await seeded.estate.store.acceptKGFact(id: seeded.ids["occupation"]!, changedBy: "reviewer", now: Self.filedAt)
        #expect(try await seeded.estate.queryFacts(review(.provisional)).facts.map(\.fact.id) == [seeded.ids["birthday"]!])
        #expect(Set(try await seeded.estate.queryFacts(review(.accepted)).facts.map(\.fact.id))
                == [seeded.ids["plain"]!, seeded.ids["occupation"]!])
        do {
            _ = try await seeded.estate.queryFacts(review(.provisional, limit: 1, cursor: cursor))
            Issue.record("an accept changes a review-state query's snapshot, so its old cursor expires")
        } catch FactQueryError.cursorExpired { }
    }

    @Test("the template mask binds the cursor")
    func templateMaskBindsCursor() async throws {
        let seeded = try await seed()
        let first = try await seeded.estate.queryFacts(query((1 << 9) | (1 << 2), limit: 1))
        let cursor = try #require(first.nextCursor)
        let second = try await seeded.estate.queryFacts(query((1 << 9) | (1 << 2), limit: 1, cursor: cursor))
        #expect(second.facts.count == 1 && second.facts[0].fact.id != first.facts[0].fact.id)
        do {
            _ = try await seeded.estate.queryFacts(query(1 << 9, limit: 1, cursor: cursor))
            Issue.record("a changed template mask must invalidate the page cursor")
        } catch FactQueryError.invalidCursor { }
    }
}
