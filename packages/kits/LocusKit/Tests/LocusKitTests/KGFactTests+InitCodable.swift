// KGFactTests+InitCodable.swift
// The designated initializer, default and Codable tests of KGFactTests.

import Testing
import Foundation
@testable import LocusKit

extension KGFactTests {

    // MARK: - Designated initializer

    @Test
    func test_init_setsAllFields() {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let fact = KGFact(
            id: "fact-1",
            subject: "drawer-42",
            predicate: "is_about",
            object: "organic_chemistry",
            sourceDrawerID: "drawer-42",
            adjectiveBitmap: 0,
            operationalBitmap: 0,
            provenanceBitmap: 0,
            filedAt: now
        )
        #expect(fact.id == "fact-1")
        #expect(fact.subject == "drawer-42")
        #expect(fact.predicate == "is_about")
        #expect(fact.object == "organic_chemistry")
        #expect(fact.sourceDrawerID == "drawer-42")
        #expect(fact.adjectiveBitmap == 0)
        #expect(fact.operationalBitmap == 0)
        #expect(fact.provenanceBitmap == 0)
        #expect(fact.filedAt == now)
    }

    @Test
    func test_defaultID_isValidUUIDString() {
        let fact = KGFact(
            subject: "s",
            predicate: "p",
            object: "o",
            sourceDrawerID: "d",
            filedAt: Date(timeIntervalSince1970: 0)
        )
        #expect(UUID(uuidString: fact.id) != nil,
                "default id must be a valid UUID string")
    }

    @Test
    func test_defaultBitmaps_areZero() {
        let fact = KGFact(
            subject: "s",
            predicate: "p",
            object: "o",
            sourceDrawerID: "d",
            filedAt: Date(timeIntervalSince1970: 0)
        )
        #expect(fact.adjectiveBitmap == 0)
        #expect(fact.operationalBitmap == 0)
        #expect(fact.provenanceBitmap == 0)
    }

    @Test
    func test_codableRoundTrip_preservesAllFields() throws {
        let original = KGFact(
            id: "fact-rt",
            subject: "subj",
            predicate: "pred",
            object: "obj",
            sourceDrawerID: "src-drawer",
            addedBy: "mootx01",
            foreignSourceKey: "drawer_alpha_0001",
            foreignRecordID: "t_fleet_works_with_skippy_0001",
            adjectiveBitmap: 0x3000,
            operationalBitmap: 0x3211,
            provenanceBitmap: 0x1234,
            filedAt: Date(timeIntervalSince1970: 1_700_000_000)
        )
        let encoder = JSONEncoder()
        let decoder = JSONDecoder()
        let data = try encoder.encode(original)
        let decoded = try decoder.decode(KGFact.self, from: data)
        #expect(decoded == original)
        // The three provenance strings must survive the round-trip by name.
        // The palace re-import dedup signature is built over foreignSourceKey,
        // so a lossy encode would silently break import idempotence rather
        // than fail loudly.
        #expect(decoded.addedBy == "mootx01")
        #expect(decoded.foreignSourceKey == "drawer_alpha_0001")
        #expect(decoded.foreignRecordID == "t_fleet_works_with_skippy_0001")
    }

    @Test
    func test_legacyCodablePayload_defaultsExtractionFields() throws {
        let data = Data(#"{"id":"legacy","subject":"Jack","predicate":"birthday","object":"June 20th","sourceDrawerID":"drawer","addedBy":"","foreignSourceKey":"","foreignRecordID":"","adjectiveBitmap":0,"operationalBitmap":0,"provenanceBitmap":0,"filedAt":0}"#.utf8)
        let decoded = try JSONDecoder().decode(KGFact.self, from: data)
        #expect(decoded.evidenceQuote.isEmpty)
        #expect(decoded.evidenceStart == -1)
        #expect(decoded.evidenceEnd == -1)
        #expect(decoded.searchProjection.isEmpty)
    }
}
