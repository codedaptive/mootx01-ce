import FactExtractionKit
import Foundation

extension TinyFactTemplateAdapter {
    static func parse(_ raw: String, predicates: Set<String>, maximum: Int, request: ShapedFactRequest) throws -> ParsedBatch {
        let decoded: Any
        do { decoded = try JSONSerialization.jsonObject(with: Data(raw.utf8)) }
        catch { throw FactExtractionError.malformedResponse("Tiny output is not valid JSON: \(error.localizedDescription)") }
        guard let native = decoded as? [String: Any] else {
            throw FactExtractionError.malformedResponse("shaped output is not an object or has unknown predicate keys")
        }
        var root: [String: Any] = [:]
        for (key, value) in native {
            guard let predicate = predicates.first(where: { $0 == key || NativeFactEvidence.fields($0).topic == key }), root[predicate] == nil else {
                throw FactExtractionError.malformedResponse("unknown or duplicated native relation")
            }
            root[predicate] = value
        }
        var output: [Parsed] = []
        let missing = predicates.subtracting(root.keys)
        var rejected = missing.sorted().map { "missing_relation:\($0)" }
        var seen = Set<String>()
        for predicate in predicates.subtracting(missing).sorted() {
            guard let records = root[predicate] as? [Any] else {
                throw FactExtractionError.malformedResponse("shaped relation must be an array of records")
            }
            for item in records {
                guard let record = item as? [String: Any] else {
                    rejected.append("malformed_candidate_fields"); continue
                }
                let fields = NativeFactEvidence.fields(predicate)
                if Set(record.keys) == Set([fields.subject, fields.value]) {
                // The native empty template is an explicit absence, not a filled claim.
                // Keep partial rows and the typed-record path strict.
                if (record[fields.subject] as? String) == "",
                   (record[fields.value] as? String) == "" { continue }
                    guard let subject = record[fields.subject] as? String, let object = record[fields.value] as? String,
                          !subject.isEmpty, !object.isEmpty else {
                        rejected.append("missing_required_verbatim_field"); continue
                    }
                    guard let input = NativeFactEvidence.input(subject: subject, predicate: predicate, object: object, request: request, allowGenericFullClause: true) else {
                        rejected.append("unvalidated_source_clause"); continue
                    }
                    guard seen.insert(identity(input.candidate.subject, predicate, object, input.candidate.evidenceQuote)).inserted else {
                        rejected.append("duplicate_model_candidate"); continue
                    }
                    switch CanonicalFactNormalizer.normalize(input) {
                    case .accepted(let value):
                        guard output.count < maximum else { throw FactExtractionError.needsSubdivision("shaped fact budget is saturated") }
                        output.append(Parsed(candidate: input.candidate, canonical: value))
                    case .rejected(let reason): rejected.append("canonical_\(reason.rawValue)")
                    }
                    continue
                }
                guard Set(record.keys).isSubset(of: ["subject", "object", "evidence", "assertionKind", "polarity", "modality", "attribution"]),
                      let subject = record["subject"] as? String, let object = record["object"] as? String,
                      let evidence = record["evidence"] as? String, let polarityText = record["polarity"] as? String,
                      let modalityText = record["modality"] as? String,
                      let assertionText = record["assertionKind"] as? String else {
                    rejected.append("malformed_candidate_fields"); continue
                }
                if let attribution = record["attribution"], !(attribution is String), !(attribution is NSNull) {
                    rejected.append("malformed_candidate_fields"); continue
                }
                guard !subject.isEmpty, !object.isEmpty, !evidence.isEmpty else {
                    rejected.append("missing_required_verbatim_field")
                    continue
                }
                let polarity = CanonicalFactPolarity(rawValue: polarityText)
                let modality = CanonicalFactModality(rawValue: modalityText)
                guard let polarity, let modality else {
                    rejected.append("unresolved_polarity_or_modality")
                    continue
                }
                guard let assertion = FactAssertionKind(rawValue: assertionText) else {
                    rejected.append("unresolved_assertion_kind")
                    continue
                }
                let attributionText = record["attribution"] as? String ?? ""
                let proofSpeaker = !attributionText.isEmpty && !evidence.contains(attributionText) ? attributionText : subject
                let proof = (!evidence.contains(subject) || (!attributionText.isEmpty && !evidence.contains(attributionText))) ? request.request.eligibleSourceSpans.first.flatMap {
                    SourceAttributionProof.createInChunk(source: request.request.sourceText, quote: evidence,
                        speaker: proofSpeaker, sourceDigest: request.request.sourceDigest, chunkSpan: $0)
                } : nil
                let candidate = FactCandidate(subject: subject, predicate: predicate, object: object,
                    evidenceQuote: evidence, confidence: 0.5, assertionKind: assertion, sourceAttributionProof: proof)
                guard seen.insert(identity(subject, predicate, object, evidence)).inserted else {
                    rejected.append("duplicate_model_candidate")
                    continue
                }
                switch CanonicalFactNormalizer.normalize(.init(candidate: candidate,
                        polarity: polarity, modality: modality,
                        attribution: proof != nil && attributionText.isEmpty ? nil : record["attribution"] as? String)) {
                case .accepted(let value):
                    guard output.count < maximum else { throw FactExtractionError.needsSubdivision("shaped fact budget is saturated") }
                    output.append(Parsed(candidate: candidate, canonical: value))
                case .rejected(let reason): rejected.append("canonical_\(reason.rawValue)")
                }
            }
        }
        return ParsedBatch(accepted: output, rejected: rejected, missing: missing)
    }

    static func identity(_ subject: String, _ predicate: String, _ object: String, _ evidence: String) -> String {
        [subject, predicate, object, evidence].map { $0.split(whereSeparator: { $0.isWhitespace }).joined(separator: " ") }
            .joined(separator: "\u{0}")
    }
}
