import ConvergenceKit
import FactExtractionKit
import Foundation
import LatticeLib
import LocusKit
import os
import PersistenceKit
import QueueKit
import SubstrateTypes

public extension GeniusLocusKit {
    nonisolated static func validateReceivedArtifact(_ result: DerivationResult,
        artifacts: [String: Data], source: DerivationSourceSnapshot,
        lattice: LatticeReceiverProfile?) -> Bool {
        if result.workKey.taskID == "fact-extraction" {
            guard result.outcome == .completeEmpty && artifacts.isEmpty ||
                  (result.outcome == .completeWithResults || result.outcome == .partial) && artifacts.count == 1 else { return false }
            if artifacts.isEmpty { return true }
            if result.outcome != .partial, let bytes = artifacts["facts-v1"], result.artifactRefs.count == 1,
               result.artifactRefs[0].kind == "kg-facts.v1",
               let facts = try? ReceivedJSON.decode([KGFact].self, from: bytes) {
                return facts.allSatisfy { validEvidence($0, source: source, result: result) }
            }
            guard let bytes = artifacts["canonical-facts-v1"], result.artifactRefs.count == 1,
                  result.artifactRefs[0].kind == "kg-canonical-facts.v1",
                  let decoded = try? ReceivedJSON.decode(ReceivedCanonicalFacts.self, from: bytes),
                  (result.outcome != .partial || !decoded.facts.isEmpty),
                  Set(decoded.facts.map(\.id)).count == decoded.facts.count,
                  Set(decoded.facts.map(\.id)) == Set(decoded.canonicalValues.keys) else { return false }
            return decoded.facts.allSatisfy { fact in
                guard validEvidence(fact, source: source, result: result), let canonical = decoded.canonicalValues[fact.id],
                      canonical.sourceAttributionProof?.validatesFact(source.text, subject: fact.subject, object: fact.object,
                          evidence: fact.evidenceQuote, attribution: canonical.attribution) != false,
                      canonical.catalogID == FactShapeCatalog.catalogID,
                      canonical.catalogDigest == FactShapeCatalog.digest,
                      // Received text compares as UTF-8 bytes.
                      ReceivedText.equal(canonical.predicateID, fact.predicate),
                      let shape = FactShapeCatalog.shape(id: canonical.shapeID),
                      shape.predicates.contains(where: { ReceivedText.equal($0, fact.predicate) }) else { return false }
                if let proof = canonical.sourceAttributionProof, proof.evidenceSpan != FactSourceSpan(start: fact.evidenceStart,
                    end: fact.evidenceEnd, startUTF8Byte: fact.evidenceStartUTF8Byte, endUTF8Byte: fact.evidenceEndUTF8Byte) { return false }
                let assertion: FactAssertionKind = switch fact.assertionKind {
                case .asserted: .asserted; case .inferred: .inferred
                case .hypothesized: .hypothesized; case .contradicted: .inferred
                }
                let input = CanonicalFactInput(candidate: .init(subject: fact.subject,
                    predicate: fact.predicate, object: fact.object, evidenceQuote: fact.evidenceQuote,
                    confidence: 1, assertionKind: assertion, sourceAttributionProof: canonical.sourceAttributionProof), polarity: canonical.polarity,
                    modality: canonical.modality, attribution: canonical.attribution)
                guard case let .accepted(normalized) = CanonicalFactNormalizer.normalize(input) else { return false }
                return ReceivedText.equal(value: canonical, normalized)
            }
        }
        if result.workKey.taskID == LatticeSuggestionAdapter.taskID {
            guard let lattice, result.artifactRefs.count == 1,
                  result.artifactRefs[0].artifactID == LatticeSuggestionAdapter.artifactID,
                  result.artifactRefs[0].kind == LatticeSuggestionAdapter.artifactKind,
                  let bytes = artifacts[LatticeSuggestionAdapter.artifactID],
                  let score = try? ReceivedJSON.decode(LatticeScoreResult.self, from: bytes),
                  score.sourceRevision == (try? source.revision.digest()),
                  score.packageID == result.packageID,
                  score.providerRecipeID == result.providerRecipeID,
                  score.policyProfileID == result.qualityProfileID,
                  score.catalogID == lattice.catalog.catalogID,
                  lattice.policy.approves(score),
                  (try? DerivationIdentity.canonicalData(score)) == bytes else { return false }
            let codes = Set(lattice.catalog.labels.map(\.code))
            return score.coverage.requestedLabels == lattice.catalog.labels.count &&
                !score.coverage.inputTruncated &&
                Set(score.coverage.coveredLabelIDs) == Set(lattice.catalog.labels.map(\.labelID)) &&
                Set(score.scores.map(\.code)).count == score.scores.count &&
                score.scores.allSatisfy { codes.contains($0.code) && $0.scoreKind == .sigmoid &&
                    $0.rawScore.isFinite && (0...1).contains($0.rawScore) }
        }
        // Every other task carries no artifact this receiver reads. `prepare`
        // calls this validator only when the result has artifacts, so an
        // artifact-free qualification receipt never reaches it.
        return false
    }
}
