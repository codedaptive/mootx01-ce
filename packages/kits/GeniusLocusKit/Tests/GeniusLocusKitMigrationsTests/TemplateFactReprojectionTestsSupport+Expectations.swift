import FactExtractionKit
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing

// Expectations for the TemplateFactReprojectionTests suite: the corrected triples, the converted
// v4 fields and the after-the-pass check both tests run.

extension TemplateFactReprojectionTests {
    /// (id, subject, predicate, object) after the pass; the shape is the predicate's catalog shape.
    static let corrected = [("fact-decision", "Bob", "other_fact", "ship on Friday"),
                            ("fact-metric", "the build", "other_fact", "12 minutes"),
                            ("fact-project", "the parser", "working_on", "in review"),
                            ("fact-purchase", "I", "purchased", "a bike"),
                            ("fact-reproject", "Ann", "other_fact", "34")]
    /// The converted v4 fields (the model lab's reference implementation `shared/common/shapes.py`
    /// `to_v4` of each stored v3 payload).
    static let convertedFields: [String: [String: String]] = [
        "fact-decision": ["actor": "Bob", "action": "ship on Friday", "object": "the release"],
        "fact-metric": ["subject": "the build", "value": "12 minutes", "qualifier": "duration"],
        "fact-project": ["object": "the parser", "action": "in review"],
        "fact-purchase": ["actor": "I", "action": "bought", "object": "a bike", "price": "$300"]]

    func expectCorrected(_ after: [String: ([String: TypedValue]?, KGFactCanonicalValue)],
                         before: [String: ([String: TypedValue]?, KGFactCanonicalValue)]) throws {
        for (id, subject, predicate, object) in Self.corrected {
            let shape = try #require(FactShapeCatalog.shape(forPredicate: predicate)?.id)
            let (row, value) = try #require(after[id])
            let fact = try #require(row)
            #expect(fact["subject"] == .text(subject), "\(id)")
            #expect(fact["predicate"] == .text(predicate), "\(id)")
            #expect(fact["object"] == .text(object), "\(id)")
            #expect(fact["searchProjection"] == .text(FactSearchProjection.build(subject: subject, predicate: predicate,
                                                                                  object: object, aliases: [])), "\(id)")
            #expect(fact["searchProjectionVersion"] == .text(FactSearchProjection.version), "\(id)")
            // The triple changed, so its span vectors are stale: bit 14 is cleared, every other bit kept.
            #expect(fact["operationalBitmap"] == .bitmap(Self.seededOperational & ~KGFact.factVectorsIndexedFlag), "\(id)")
            #expect(value.normalizedValue == object && value.predicateID == predicate && value.shapeID == shape, "\(id)")
            // A converted payload holds v4 fields and the installed library's digest; a payload only
            // re-projected keeps its fields and its digest. Other keys, the id and everything else are kept.
            let payload = try #require(value.templatePayload), old = try #require(before[id]!.1.templatePayload)
            if let converted = Self.convertedFields[id] {
                #expect(payload.fields == converted, "\(id)")
                #expect(old.libraryDigest == "switch-era" && payload.libraryDigest == "template-projection-v2", "\(id)")
            } else {
                #expect(payload.fields == old.fields && payload.libraryDigest == old.libraryDigest, "\(id)")
            }
            #expect(payload.template == old.template && payload.variant == old.variant && payload.parent == old.parent
                && payload.bit == old.bit && payload.speaker == old.speaker
                && payload.sourceRowID == old.sourceRowID && payload.conversationDate == old.conversationDate, "\(id)")
            #expect(fact["evidenceQuote"] == before[id]!.0?["evidenceQuote"], "\(id)")
            #expect(fact["derivation_result_id"] == before[id]!.0?["derivation_result_id"], "\(id)")
        }
        for id in ["fact-assistant", "fact-retired", "fact-unprojectable", "fact-orphan", "fact-pending"] {
            #expect(after[id]!.0 == before[id]!.0, "\(id)")
            #expect(after[id]!.1 == before[id]!.1, "\(id)")
        }
    }
}
