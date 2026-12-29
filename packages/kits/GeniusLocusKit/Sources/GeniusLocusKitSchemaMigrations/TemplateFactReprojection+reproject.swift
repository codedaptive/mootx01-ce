import FactExtractionKit
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit

extension TemplateFactReprojection {
    static func reproject(row: StorageRow, factID: String, storage: any Storage,
                                  library: FactTemplateLibrary, report: inout TemplateFactReprojectionReport) async throws {
        // SQLite reports JSON's physical BLOB storage on a reopened estate.
        let bytes: Data
        switch row["canonical_payload"] {
        case .json(let value)?, .blob(let value)?: bytes = value
        default: return
        }
        // The shared decoder and identity check, as readers apply them: a row
        // they skip (another shape, or columns that disagree with the payload)
        // is left exactly as it is. An earlier-encoding row is converted by the
        // canonical payload convergence, which runs first, or is one readers skip.
        guard let stored = FactCanonicalValueStore.decodePayload(bytes),
              FactCanonicalValueStore.identityColumnsMatch(row, stored),
              let storedPayload = stored.templatePayload else { return }
        report.examined += 1
        var payload = try JSONDecoder().decode(FactTemplatePayload.self, from: JSONEncoder().encode(storedPayload))
        guard let definition = library.templates[payload.template] else {
            report.missingTemplate += 1; return
        }
        let convertedFields = definition.convertedFields(payload.fields)
        if let convertedFields {
            // A converted payload holds the installed library's fields, so it takes that library's
            // digest: its v3 digest would fail the storage guard against the library it matches.
            // A payload only re-projected keeps its fields and its digest.
            payload = FactTemplatePayload(template: payload.template, variant: payload.variant, parent: payload.parent,
                fields: convertedFields, conversationDate: payload.conversationDate, speaker: payload.speaker,
                sourceRowID: payload.sourceRowID, libraryDigest: library.digest, bit: payload.bit,
                confidence: payload.confidence, finderConfidence: payload.finderConfidence)
        }
        guard let value = FactTemplateProjection.canonical(payload: payload, library: library) else {
            report.unprojectable += 1; return
        }
        let triple = FactTemplateProjection.project(payload, library: library)
        guard let fact = try await storage.rowStore.query(table: "kg_facts",
            where: .eq(Column(table: "kg_facts", name: "id"), .text(factID)), orderBy: [], limit: 1, offset: nil).first else {
            report.missingFact += 1; return
        }
        guard case .text(let resultID)? = fact["derivation_result_id"], !resultID.isEmpty,
              try await storage.rowStore.count(table: "derivation_acceptance",
                  where: .eq(Column(table: "derivation_acceptance", name: "result_id"), .text(resultID))) > 0 else {
            report.awaitingAcceptance += 1; return
        }
        let searchProjection = FactSearchProjection.build(subject: triple.subject, predicate: triple.predicate,
                                                          object: triple.object, aliases: [])
        var factValues: [String: TypedValue] = ["subject": .text(triple.subject), "predicate": .text(triple.predicate),
            "object": .text(triple.object), "searchProjection": .text(searchProjection)]
        // The fact's two span vectors (GENIUSLOCUSKIT_SPEC § FACT_VECTORS)
        // encode its subject and its predicate + object. A rewritten triple
        // makes them stale, so the rewrite clears operational bit 14
        // (`factVectorsIndexed`) and the span-encode duty re-encodes the fact
        // under the active encoder. Only the triple matters here: a change to
        // the search projection or the canonical row alone leaves the vectors
        // current, and every other operational bit is kept. Only a fact whose
        // public typed state is Cluster A is live: on a retired fact bit 14 means its
        // vector rows still await deletion by the retired-fact sweep, and
        // clearing it would orphan them.
        // The columns are typed BITMAP; a row written as a plain integer reads the same.
        func int64(_ value: TypedValue?) -> Int64? {
            switch value {
            case .bitmap(let v)?, .int(let v)?: v
            default: nil
            }
        }
        let bitmap = int64(fact["operationalBitmap"])
        let active = State(rawValue: Int((int64(fact["adjectiveBitmap"]) ?? 0) & 0x3F))?.isClusterA == true
        if active, ["subject", "predicate", "object"].contains(where: { fact[$0] != factValues[$0] }),
           let bitmap, bitmap & KGFact.factVectorsIndexedFlag != 0 {
            factValues["operationalBitmap"] = .bitmap(bitmap & ~KGFact.factVectorsIndexedFlag)
        }
        let canonical = KGFactCanonicalValue(catalogID: value.catalogID, catalogDigest: value.catalogDigest,
            shapeID: value.shapeID, predicateID: value.predicateID, valueType: stored.valueType,
            normalizedValue: value.normalizedValue, temporalPrecision: stored.temporalPrecision,
            assertionKind: stored.assertionKind, polarity: stored.polarity, modality: stored.modality,
            attribution: stored.attribution, payloadVersion: stored.payloadVersion,
            sourceAttributionProof: stored.sourceAttributionProof,
            templatePayload: convertedFields == nil ? storedPayload
                : try JSONDecoder().decode(KGFactTemplatePayload.self, from: JSONEncoder().encode(payload)))
        guard factValues.contains(where: { fact[$0.key] != $0.value }) || canonical != stored else {
            report.unchanged += 1; return
        }
        try await storage.transaction(isolation: .serializable) { [factValues] transaction in
            _ = try await transaction.rowStore.update(table: "kg_facts", values: factValues,
                where: .eq(Column(table: "kg_facts", name: "id"), .text(factID)))
            try await FactCanonicalValueStore.insert(canonical, factID: factID, rowStore: transaction.rowStore)
        }
        report.rewritten += 1
        if convertedFields != nil { report.converted += 1 }
    }
}
