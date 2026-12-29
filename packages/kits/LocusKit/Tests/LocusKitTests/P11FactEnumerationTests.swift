// P11FactEnumerationTests.swift
// The P11 canonical fact enumeration suite: its seeded estate and value
// mappers. The tests are in the P11FactEnumerationTests+<Part>.swift files
// beside this one; the fixture types are in P11FactFixture.swift and
// P11SeededEstate.swift.

import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite("P11 canonical fact enumeration", .serialized, .scratchDirectory)
struct P11FactEnumerationTests {
    /// Accepted entries' primary facts use their fixture index times `timeStep`
    /// as the offset from a fixed filing instant; role facts use that instant.
    /// Source captures have distinct instants independently of `timeStep`.
    func seedEstate(timeStep: TimeInterval = 0) async throws -> P11SeededEstate {
        let fixture = try P11FactFixture.load()
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        let estate = try await Estate.create(storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "p11-fact-enumeration"), now: TestInstant.now)
        try await storage.open(schema: FactCanonicalValueStore.schemaDeclaration)

        let workLineage = UUID(uuidString: "11000000-0000-4000-8000-000000000001")!
        let ordered = fixture.entries.filter { $0.key == "work-superseded" }
            + fixture.entries.filter { $0.key != "work-superseded" }.sorted { $0.key < $1.key }
        var drawers: [String: Drawer] = [:]
        // Distinct instants make a later work-lineage capture the earlier source's visible successor.
        for (i, entry) in ordered.enumerated() {
            let lineage = entry.key.hasPrefix("work-") ? workLineage : UUID()
            drawers[entry.key] = try await estate.capture(CaptureFrame(
                content: entry.candidate.evidenceQuote, channel: .typed,
                room: "p11-\(entry.key)", latticeAnchor: LatticeAnchor(udcCode: "004"),
                addedBy: "p11-fixture", embeddingModelID: "p11-test",
                sensitivity: entry.key == "work-current" ? .elevated : .normal, lineageID: lineage), now: Date(timeIntervalSince1970: 1_700_000_000 + Double(i)))
        }

        for (index, entry) in fixture.entries.enumerated() where entry.outcome == "accepted" {
            guard let drawer = drawers[entry.key], let normalized = entry.normalizedValue,
                  let shapeID = entry.shapeID else { continue }
            let assertion: KGAssertionKind = entry.candidate.assertionKind == "hypothesized"
                ? .hypothesized : .asserted
            let source = drawer.content
            let scalarCount = source.unicodeScalars.count
            let sourceDigest = Self.digest(source)
            let factID = "p11-\(entry.key)"
            let fact = KGFact(id: factID, subject: entry.candidate.subject,
                predicate: entry.candidate.predicate, object: entry.candidate.object,
                sourceDrawerID: drawer.id, addedBy: "p11-fixture",
                evidenceQuote: entry.candidate.evidenceQuote, evidenceStart: 0,
                evidenceEnd: scalarCount, evidenceStartUTF8Byte: 0,
                evidenceEndUTF8Byte: source.utf8.count, sourceDigest: sourceDigest,
                extractorProviderID: "fixture", extractorModelID: "fixture",
                extractorModelVersion: "1", extractionSchemaVersion: "p11-v1",
                operationalBitmap: Int64(assertion.rawValue) << 4,
                filedAt: Date(timeIntervalSince1970: 1_800_000_000 + Double(index) * timeStep))
            try await estate.store.addKGFact(fact)
            let canonical = KGFactCanonicalValue(
                catalogID: "fact-shapes-development-v1",
                catalogDigest: "900f625b178df6bdc6268a4fc066ab50ef2ff6d6acc69ec19e95ded1b4f989ec",
                shapeID: shapeID, predicateID: entry.candidate.predicate,
                valueType: entry.candidate.predicate == "birthday_on" ? .date : .text,
                normalizedValue: normalized, temporalPrecision: Self.precision(entry.precision),
                assertionKind: assertion, polarity: Self.polarity(entry.polarity),
                modality: Self.modality(entry.modality), attribution: entry.attribution, payloadVersion: 1)
            try await FactCanonicalValueStore.insert(canonical, factID: factID,
                rowStore: storage.rowStore)
            if entry.key.hasPrefix("work-") {
                let role = entry.key == "work-current" ? "designer" : "researcher"
                let roleFact = KGFact(id: "p11-\(entry.key)-role", subject: "Jacke", predicate: "has_role",
                    object: role, sourceDrawerID: drawer.id, addedBy: "p11-fixture",
                    evidenceQuote: entry.candidate.evidenceQuote, evidenceStart: 0,
                    evidenceEnd: scalarCount, evidenceStartUTF8Byte: 0,
                    evidenceEndUTF8Byte: source.utf8.count, sourceDigest: sourceDigest,
                    extractorProviderID: "fixture", extractorModelID: "fixture",
                    extractorModelVersion: "1", extractionSchemaVersion: "p11-v1",
                    operationalBitmap: Int64(assertion.rawValue) << 4,
                    filedAt: Date(timeIntervalSince1970: 1_800_000_000))
                try await estate.store.addKGFact(roleFact)
                try await FactCanonicalValueStore.insert(KGFactCanonicalValue(
                    catalogID: "fact-shapes-development-v1",
                    catalogDigest: "900f625b178df6bdc6268a4fc066ab50ef2ff6d6acc69ec19e95ded1b4f989ec",
                    shapeID: "work", predicateID: "has_role", valueType: .text,
                    normalizedValue: role, temporalPrecision: nil, assertionKind: assertion,
                    polarity: .positive, modality: .factual, attribution: nil, payloadVersion: 1),
                    factID: roleFact.id, rowStore: storage.rowStore)
            }
        }
        return P11SeededEstate(estate: estate, url: url, fixture: fixture,
            sourceIDs: Dictionary(uniqueKeysWithValues: drawers.map { ($0.key, $0.value.id) }))
    }

    static func digest(_ text: String) -> String {
        SHA256.hash(data: Data(text.utf8)).map { String(format: "%02x", $0) }.joined()
    }

    private static func precision(_ value: String?) -> KGFactTemporalPrecision? {
        switch value { case "day": .day; case "monthDay": .monthDay; case "month": .month; case "year": .year; default: nil }
    }

    private static func polarity(_ value: String) -> KGFactPolarity {
        value == "negative" ? .negative : value == "unknown" ? .unknown : .positive
    }

    private static func modality(_ value: String) -> KGFactModality {
        switch value { case "quoted": .quoted; case "hypothetical": .hypothetical;
        case "uncertain": .uncertain; default: .factual }
    }
}
