import CloudKit
import ConvergenceKit
import ConvergenceKitCloudKit
import FactExtractionKit
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LatticeLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport
@_spi(Testing) @testable import GeniusLocusKit

// P14DerivationSyncTests: the receiver compares the stored template payload, and mixed extraction
// transports only accepted facts with its rejection counts.

extension P14DerivationSyncTests {
    @Test("the receiver compares the stored template payload: an altered confidence is refused, as Rust refuses it")
    func receiverRefusesAnAlteredTemplatePayload() async throws {
        let p = try await pair()
        try await sendAll(p)
        let factID = try #require(try await visibleFactIDs(p.sb).first)
        let payload = try JSONDecoder().decode(TypedFactArtifact.self, from: try await canonicalPayload(p.sb, resultID: p.result.resultID))
        let original = try #require(payload.canonicalValues[factID])
        let template = FactTemplatePayload(template: "birthday", variant: nil, parent: "Personal", fields: ["subject": "Jack"],
            conversationDate: nil, speaker: nil, sourceRowID: "source#0", libraryDigest: "lib", bit: 3,
            confidence: 0.91, finderConfidence: 0.8)
        func templated(_ confidence: Double) -> CanonicalFactValue {
            CanonicalFactValue(catalogID: original.catalogID, catalogDigest: original.catalogDigest, shapeID: original.shapeID,
                predicateID: original.predicateID, valueType: original.valueType, normalizedValue: original.normalizedValue,
                temporalPrecision: original.temporalPrecision, assertionKind: original.assertionKind, polarity: original.polarity,
                modality: original.modality, attribution: original.attribution, payloadVersion: 3,
                templatePayload: template.scored(confidence: confidence, finderConfidence: 0.8))
        }
        let fact = try #require(payload.facts.first { $0.id == factID })
        var canonical = payload.canonicalValues
        canonical[factID] = templated(0.91)
        let artifact = try JSONEncoder().encode(TypedFactArtifact(facts: payload.facts, canonicalValues: canonical,
            rejectionReasonCounts: payload.rejectionReasonCounts))
        let artifacts = ["canonical-facts-v1": artifact]
        // The stored row carries the artifact's payload: the comparison passes.
        try await FactCanonicalValueStore.insert(FactDerivationAdapter.storedCanonicalValue(templated(0.91),
            assertionKind: fact.assertionKind), factID: factID, rowStore: p.sb.rowStore)
        #expect(try await GeniusLocusKit.validateReceivedFactRows(p.result, artifacts: artifacts, rowStore: p.sb.rowStore))
        // Only the stored confidence differs: refused.
        try await FactCanonicalValueStore.insert(FactDerivationAdapter.storedCanonicalValue(templated(0.99),
            assertionKind: fact.assertionKind), factID: factID, rowStore: p.sb.rowStore)
        #expect(try await !GeniusLocusKit.validateReceivedFactRows(p.result, artifacts: artifacts, rowStore: p.sb.rowStore))
        // Through the receiver: a stored template payload the artifact does not carry waits, never accepts.
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID, policies: p.policies, now: now) == .waiting)
        try await p.a.close(p.ah); try await p.b.close(p.bh)
    }

    @Test("mixed extraction transports only accepted facts and preserves rejection counts as opaque diagnostics")
    func mixedResultsRemainRetrievableAfterTransport() async throws {
        let p = try await pair(mixedResults: true)
        #expect(p.result.outcome == .completeWithResults)
        let senderPayload = try await canonicalPayload(p.sa, resultID: p.result.resultID)
        let document = try #require(JSONSerialization.jsonObject(with: senderPayload) as? [String: Any])
        let counts = try #require(document["rejectionReasonCounts"] as? [String: Int])
        #expect(counts == ["duplicate_model_candidate": 2, "missing_required_verbatim_field": 1])
        let acceptedFacts = try #require(document["facts"] as? [[String: Any]])
        #expect(acceptedFacts.count == 1)
        #expect(try await rows(p.sa, "kg_facts").count == 1)
        try await sendAll(p)
        #expect(try await visible(p).isEmpty)
        #expect(try await canonicalPayload(p.sb, resultID: p.result.resultID) == senderPayload,
            "Transport must preserve diagnostics without turning them into facts")
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID,
            policies: p.policies, now: now) == .accepted)
        let page = try await p.b.queryFacts(.init(catalogID: FactShapeCatalog.catalogID,
            shapeID: "birthday", predicateIDs: ["birthday_on"], limit: 10), in: p.bh)
        #expect(page.facts.count == 1)
        #expect(page.facts.first?.fact.subject == "Jack")
        #expect(page.facts.first?.canonicalValue.normalizedValue == "--06-20")
        #expect(page.facts.first?.fact.evidenceQuote == p.source.content)
        #expect(try await rows(p.sb, "kg_facts").count == 1)
        #expect(try await rows(p.sb, "kg_fact_canonical_values").count == 1)
        #expect(await p.extractor.calls == 1, "The receiver must not rerun extraction")
        let left = try await p.transport.outboxCountB()
        #expect(left == 0, "the receiver's acceptance ships nothing; it left \(left) outbox entries")
        try await p.a.close(p.ah); try await p.b.close(p.bh)
    }
}
