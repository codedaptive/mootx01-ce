import FactExtractionKit
import Foundation
import LocusKit
import os
import PersistenceKit
import SubstrateTypes

extension FactDerivationAdapter {
    /// Publishes typed facts for one source; same guarded-row staging and
    /// refusal as `publish`.
    static func publishTyped(estateID: String, source: Drawer, recipeID: String,
        spec: FactExtractorModelSpec, library: FactTemplateLibrary?, facts: [KGFact], progress: TypedFactProgress,
        store: DrawerStore, derivations: DerivationStore, now: Date, qualifiedProfile: QualifiedWorkerProfile? = nil,
        onDiscardFailure: (@Sendable (String) async -> Void)? = nil) async throws -> Int? {
        try await publishingAgainstGuardedRow(store: store, derivations: derivations, source: source,
                                              onDiscardFailure: onDiscardFailure) { current, verdict in
            try await publishTypedAttempt(estateID: estateID, source: current, recipeID: recipeID, spec: spec,
                library: library, facts: facts, progress: progress, store: store, derivations: derivations, now: now,
                qualifiedProfile: qualifiedProfile, verdict: verdict)
        }
    }

    private static func publishTypedAttempt(estateID: String, source: Drawer, recipeID: String,
        spec: FactExtractorModelSpec, library: FactTemplateLibrary?, facts: [KGFact], progress: TypedFactProgress,
        store: DrawerStore, derivations: DerivationStore, now: Date,
        qualifiedProfile: QualifiedWorkerProfile?, verdict: GuardVerdictBox) async throws -> Int? {
        // Stage the facts as they are stored (see `publishAttempt`). The stored
        // ids are inherited before the canonical values are keyed by id below.
        let work = typedWorkKey(estateID: estateID, source: source)
        let facts = try await store.inheritStoredFactIdentities(facts.map {
            $0.normalizedForSource(adjectiveBitmap: source.adjectiveBitmap, provenance: source.provenance)
        }, sourceID: source.id, workKeyDigest: try work.digest())
        if let profile = qualifiedProfile {
            guard profile.taskID == work.taskID, profile.contractVersion > 0, profile.rank >= 0,
                  profile.packageID == "\(spec.modelID)@\(spec.modelVersion)", profile.providerRecipeID == recipeID,
                  !profile.qualityProfileID.isEmpty else { throw DerivationStoreError.invalid("qualified publication identity mismatch") }
        }
        let publicationProfile = qualifiedProfile?.qualityProfileID ?? qualityProfileID(spec)
        let publicationRank = qualifiedProfile?.rank ?? localPublicationRank
        let attemptedCoverage = progress.coverage
        let completedOutcome: DerivationOutcome = facts.isEmpty ? .completeEmpty : .completeWithResults
        let complete = attemptedCoverage.validates(sourceUTF8ByteCount: source.content.utf8.count, outcome: completedOutcome)
        let covered = DerivationCoverage(requestedShapeIDs: attemptedCoverage.requestedShapeIDs,
            coveredRangesByShape: attemptedCoverage.coveredRangesByShape, omittedRanges: attemptedCoverage.omittedRanges,
            complete: complete, reason: attemptedCoverage.reason)
        let outcome: DerivationOutcome = complete ? completedOutcome : .partial
        guard covered.validates(sourceUTF8ByteCount: source.content.utf8.count, outcome: outcome),
              complete || !facts.isEmpty,
              facts.count == progress.candidates.count, Set(facts.map(\.id)).count == facts.count,
              !facts.isEmpty || (progress.rejectionReasonCounts ?? [:]).isEmpty else {
            throw FactExtractionError.invalidRequest("typed source coverage is incomplete")
        }
        for item in progress.candidates {
            let c = item.candidate, value = item.canonicalValue
            guard c.sourceAttributionProof == value.sourceAttributionProof,
                  c.sourceAttributionProof == nil || c.sourceAttributionProof?.evidenceSpan == c.evidenceSpan,
                  c.sourceAttributionProof?.validatesFact(source.content, subject: c.subject, object: c.object,
                    evidence: c.evidenceQuote, attribution: value.attribution) != false else {
                throw FactExtractionError.invalidRequest("invalid source attribution proof in checkpoint")
            }
            let raw = FactCandidate(subject: c.subject, predicate: c.predicate, object: c.object,
                evidenceQuote: c.evidenceQuote, confidence: c.confidence, assertionKind: c.assertionKind, searchAliases: c.searchAliases,
                sourceAttributionProof: c.sourceAttributionProof)
            guard Self.validatesCanonical(candidate: raw, value: value, source: source.content, library: library) else {
                throw FactExtractionError.invalidRequest("checkpoint canonical normalization is invalid")
            }
        }
        let values = Dictionary(uniqueKeysWithValues: zip(facts, progress.candidates).map { ($0.0.id, $0.1.canonicalValue) })
        let artifact = TypedFactArtifact(facts: facts, canonicalValues: values, rejectionReasonCounts: progress.rejectionReasonCounts)
        let bytes = try Self.factArtifactData(artifact)
        let reference = DerivationArtifactRef(artifactID: "canonical-facts-v1", kind: "kg-canonical-facts.v1",
            digest: DerivationIdentity.rawDigest(bytes), byteCount: bytes.count)
        let result = try DerivationResult(workKey: work, producerDeviceID: "local",
            packageID: "\(spec.modelID)@\(spec.modelVersion)", providerRecipeID: recipeID,
            qualityProfileID: publicationProfile, outcome: outcome,
            coverage: covered, artifactRefs: facts.isEmpty ? [] : [reference],
            createdAt: EpochMillis.from(now))
        try await derivations.stage(result)
        verdict.recordStaged(result.resultID)
        if !facts.isEmpty { try await derivations.stagePart(.init(resultID: result.resultID,
            artifactID: reference.artifactID, partIndex: 0, bytes: bytes)) }
        let snapshot = DerivationSourceSnapshot(revision: work.sourceRevision, text: source.content,
            eligible: source.isFactExtractionSource)
        let policy = DerivationAcceptancePolicy(taskID: taskID, semanticRecipeID: typedSemanticRecipeID,
            catalogID: FactShapeCatalog.catalogID, targetPolicyRevision: typedTargetPolicyRevision,
            qualityRanks: [publicationProfile: publicationRank],
            // The drain publishes under the estate's active recipe (see `publishAttempt`).
            activeProviderRecipeID: recipeID)
        let preparation = try await derivations.prepare(resultID: result.resultID, source: snapshot,
            policy: policy, validateArtifacts: { candidate, artifacts, snapshot in
                guard candidate.artifactRefs.count == 1,
                      candidate.artifactRefs[0].kind == "kg-canonical-facts.v1",
                      let payload = artifacts["canonical-facts-v1"], payload == bytes,
                      let decoded = try? JSONDecoder().decode(TypedFactArtifact.self, from: payload),
                      Set(decoded.canonicalValues.keys) == Set(decoded.facts.map(\.id)) else { return false }
                let sourceBytes = Array(snapshot.text.utf8)
                return decoded.facts.allSatisfy { fact in
                    guard let value = decoded.canonicalValues[fact.id],
                          value.catalogID == FactShapeCatalog.catalogID, value.catalogDigest == FactShapeCatalog.digest,
                          ReceivedText.equal(value.predicateID, fact.predicate),
                          FactShapeCatalog.contains(shapeID: value.shapeID, predicateID: value.predicateID),
                          fact.sourceDrawerID == snapshot.revision.sourceID,
                          fact.sourceDigest == snapshot.revision.contentDigest,
                          fact.evidenceStartUTF8Byte >= 0, fact.evidenceEndUTF8Byte > fact.evidenceStartUTF8Byte,
                          fact.evidenceEndUTF8Byte <= sourceBytes.count else { return false }
                    if let proof = value.sourceAttributionProof, proof.evidenceSpan != FactSourceSpan(start: fact.evidenceStart,
                        end: fact.evidenceEnd, startUTF8Byte: fact.evidenceStartUTF8Byte, endUTF8Byte: fact.evidenceEndUTF8Byte) { return false }
                    return value.sourceAttributionProof?.validatesFact(snapshot.text, subject: fact.subject, object: fact.object,
                        evidence: fact.evidenceQuote, attribution: value.attribution) != false &&
                        Data(sourceBytes[fact.evidenceStartUTF8Byte..<fact.evidenceEndUTF8Byte]) == Data(fact.evidenceQuote.utf8)
                }
            })
        guard preparation.disposition == .ready, let prepared = preparation.prepared else {
            throw DerivationStoreError.invalid(preparation.reason ?? "typed result not ready")
        }
        // LocusKit writes each fact's canonical value with the fact (a new row,
        // or a refreshed one) and leaves a withdrawn row's value alone.
        let storedValues = try Dictionary(facts.map { fact in
            guard let value = values[fact.id] else { throw DerivationStoreError.invalid("canonical publication vocabulary") }
            return (fact.id, try storedCanonicalValue(value, assertionKind: fact.assertionKind))
        }, uniquingKeysWith: { first, _ in first })
        let context = FactDerivationPublicationContext(resultID: result.resultID,
            workKeyDigest: try work.digest(), sourceRevisionDigest: try work.sourceRevision.digest(),
            expectedContentKind: source.contentKind.rawValue, sourceComplete: complete,
            canonicalValues: storedValues)
        return try await store.publishExtractedFacts(sourceID: source.id, expectedContent: source.content,
            recipeID: recipeID, facts: facts, now: now, derivation: context,
            acceptDerivation: { rows, guardSource in
                let decided = guardVerdict(guardSource, source)
                guard decided == .passed else { verdict.set(decided); return .refuse }
                let state = State(rawValue: Int(guardSource.adjectiveBitmap & stateFieldMask))
                let current = DerivationSourceSnapshot(revision: SourceRevision(estateID: estateID,
                    sourceID: guardSource.sourceID, contentDigest: DerivationIdentity.contentDigest(guardSource.content),
                    contextRevision: "content-kind:\(guardSource.contentKind)"), text: guardSource.content,
                    eligible: state?.isClusterA == true || state == .superseded)
                // This device's own publication: a qualification receipt it
                // cites that is not accepted here, or that fails any check,
                // is refused, so nothing invalid is published.
                // Read through the transaction's rows.
                guard try await GeniusLocusKit.validateQualificationProof(result, rows: rows, policies: nil,
                        sourceUTF8ByteCount: source.content.utf8.count) == .valid else { return .refuse }
                switch try await DerivationStore.commit(prepared, currentSource: current, rowStore: rows) {
                case .accepted: return .publish
                case .retained: return .retainExisting
                default: return .refuse
                }
            })
    }
}
