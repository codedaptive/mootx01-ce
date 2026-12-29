// QueryProofGroundingTokenTests.swift
// The query-proof suite and its shared fixture (Case, visibleFactIDs, queriedEvidence); the tests are in QueryProofGroundingTokenTests+*.swift.
import CryptoKit
import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

/// `Estate.queryFacts` checks a stored fact's attribution proof with LocusKit's
/// copy of it (`KGSourceAttributionProof.validatesFact`). The rows it reads can
/// be ones the GLK receiver wrote from a Rust peer's artifact, so the copy must
/// agree with the receiver's proof: Rust's grounding tokens, a White_Space
/// blank check and UTF-8 byte comparison (LOCUSKIT_SPEC § Canonical fact
/// enumeration and source history). A
/// fact the receiver accepts is then visible to a query, and a fact it refuses
/// is not shown either.
@Suite("Query proof grounding tokens", .serialized, .scratchDirectory)
struct QueryProofGroundingTokenTests {
    /// One fact as the receiver stores it from a peer artifact: the fact is
    /// decoded from the `facts` wire form (Swift `KGFact` keys, `filedAt` in
    /// reference-date seconds), its proof built over the stored source.
    struct Case {
        let name: String
        let source: String
        let quote: String
        let speaker: String
        let subject: String
        let object: String
        let attribution: String?
        /// Without a proof (payload version 1) the offsets are those of
        /// `spanText` in the source, which may differ from the stored quote.
        var withProof = true
        var spanText: String? = nil
    }

    private func digest(_ text: String) -> String {
        SHA256.hash(data: Data(text.utf8)).map { String(format: "%02x", $0) }.joined()
    }

    /// Stores each case (drawer, fact decoded from wire JSON, canonical value
    /// with the proof) and returns the ids `queryFacts` lists.
    func visibleFactIDs(_ cases: [Case]) async throws -> Set<String> {
        Set(try await queriedEvidence(cases).keys)
    }

    /// As `visibleFactIDs`, with each listed fact's `evidenceAvailable`.
    func queriedEvidence(_ cases: [Case]) async throws -> [String: Bool] {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        let estate = try await Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "query-proof"),
            now: TestInstant.now)
        try await storage.open(schema: FactCanonicalValueStore.schemaDeclaration)
        var drawers: [String] = []
        for (index, c) in cases.enumerated() {
            let drawer = try await estate.capture(CaptureFrame(content: c.source, channel: .typed, room: "proof",
                latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "fixture", embeddingModelID: "fixture"), now: Date(timeIntervalSince1970: 1_700_000_000))
            drawers.append(drawer.id)
            let sourceDigest = digest(c.source)
            let proof: KGSourceAttributionProof?
            let span: KGSourceAttributionSpan
            if c.withProof {
                let built = try #require(KGSourceAttributionProof.createInChunk(source: c.source, quote: c.quote,
                    speaker: c.speaker, sourceDigest: sourceDigest, chunkSpan: .init(start: 0, end: c.source.unicodeScalars.count,
                        startUTF8Byte: 0, endUTF8Byte: c.source.utf8.count)), "\(c.name)")
                proof = built; span = built.evidenceSpan
            } else {
                let located = try #require(c.source.range(of: c.spanText ?? c.quote, options: .literal), "\(c.name)")
                let left = c.source[..<located.lowerBound], through = c.source[..<located.upperBound]
                proof = nil
                span = .init(start: left.unicodeScalars.count, end: through.unicodeScalars.count,
                    startUTF8Byte: left.utf8.count, endUTF8Byte: through.utf8.count)
            }
            let wire: [String: Any] = [
                "id": "query-proof-\(index)", "subject": c.subject, "predicate": "recommended", "object": c.object,
                "sourceDrawerID": drawer.id, "addedBy": "peer", "evidenceQuote": c.quote,
                "evidenceStart": span.start, "evidenceEnd": span.end,
                "evidenceStartUTF8Byte": span.startUTF8Byte, "evidenceEndUTF8Byte": span.endUTF8Byte,
                "sourceDigest": sourceDigest, "extractorProviderID": "peer", "extractorModelID": "model",
                "extractorModelVersion": "1", "extractionSchemaVersion": "proof-fixture",
                "adjectiveBitmap": 0, "operationalBitmap": 0, "provenanceBitmap": 0, "filedAt": 821_692_800.5]
            let fact = try JSONDecoder().decode(KGFact.self, from: JSONSerialization.data(withJSONObject: wire))
            try await estate.store.addKGFact(fact)
            try await FactCanonicalValueStore.insert(KGFactCanonicalValue(catalogID: "fact-shapes-development-v1",
                catalogDigest: "fixture", shapeID: "assistant_info", predicateID: "recommended", valueType: .text,
                normalizedValue: c.object, temporalPrecision: nil, assertionKind: .asserted, polarity: .positive,
                modality: .factual, attribution: c.attribution, payloadVersion: proof == nil ? 1 : 2, sourceAttributionProof: proof),
                factID: fact.id, rowStore: storage.rowStore)
        }
        let page = try await estate.queryFacts(FactQuery(catalogID: "fact-shapes-development-v1",
            predicateIDs: ["recommended"], scope: .sourceIDs(drawers), limit: 50))
        await storage.close()
        return Dictionary(uniqueKeysWithValues: page.facts.map { ($0.fact.id, $0.source.evidenceAvailable) })
    }
}
