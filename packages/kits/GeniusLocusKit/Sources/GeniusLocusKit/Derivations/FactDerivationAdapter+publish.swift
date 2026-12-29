import FactExtractionKit
import Foundation
import LocusKit
import os
import PersistenceKit
import SubstrateTypes

extension FactDerivationAdapter {
    /// Publishes untyped facts for one source, staged from the source row the
    /// publication transaction guards (`publishingAgainstGuardedRow`). Throws
    /// `FactPublicationRefusal.sourceChangedDuringExtraction` when the source's
    /// access or provenance changed since inference.
    public static func publish(estateID: String, source: Drawer, recipeID: String,
                               spec: FactExtractorModelSpec, facts: [KGFact],
                               store: DrawerStore, derivations: DerivationStore, now: Date, qualifiedProfile: QualifiedWorkerProfile? = nil,
                               onDiscardFailure: (@Sendable (String) async -> Void)? = nil) async throws -> Int? {
        try await publishingAgainstGuardedRow(store: store, derivations: derivations, source: source,
                                              onDiscardFailure: onDiscardFailure) { current, verdict in
            try await publishAttempt(estateID: estateID, source: current, recipeID: recipeID, spec: spec, facts: facts,
                store: store, derivations: derivations, now: now, qualifiedProfile: qualifiedProfile, verdict: verdict)
        }
    }

    private static func publishAttempt(estateID: String, source: Drawer, recipeID: String,
                                       spec: FactExtractorModelSpec, facts: [KGFact],
                                       store: DrawerStore, derivations: DerivationStore, now: Date,
                                       qualifiedProfile: QualifiedWorkerProfile?, verdict: GuardVerdictBox) async throws -> Int? {
        // Stage the facts with this source read's access policy, provenance
        // and state, as the store writes a new row, so the artifact records
        // that policy and a new row matches it bit for bit. A fact matching a
        // stored claim takes the stored id here, before the artifact is
        // digested, so the artifact names the row it refreshes and a replay of
        // the same recipe stays a replay (LOCUSKIT_SPEC § FACT_EXTRACTION,
        // Identity refresh). A refreshed row agrees with the artifact on the
        // claim and the refreshed columns; its review state, access bits,
        // provenance and bit 13 stay the row's own.
        let work = workKey(estateID: estateID, source: source)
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
        let sourceDigest = work.sourceRevision.contentDigest
        let bytes = try Self.factArtifactData(facts)
        let ref = DerivationArtifactRef(artifactID: "facts-v1", kind: "kg-facts.v1",
            digest: DerivationIdentity.rawDigest(bytes), byteCount: bytes.count)
        let covered = DerivationCoverage(requestedShapeIDs: [shapeID],
            coveredRangesByShape: [shapeID: [.init(start: 0, end: source.content.utf8.count)]], complete: true)
        let result = try DerivationResult(workKey: work, producerDeviceID: "local",
            packageID: "\(spec.modelID)@\(spec.modelVersion)", providerRecipeID: recipeID,
            qualityProfileID: publicationProfile, outcome: facts.isEmpty ? .completeEmpty : .completeWithResults,
            coverage: covered, artifactRefs: facts.isEmpty ? [] : [ref],
            createdAt: EpochMillis.from(now))
        try await derivations.stage(result)
        verdict.recordStaged(result.resultID)
        if !facts.isEmpty { try await derivations.stagePart(.init(resultID: result.resultID,
            artifactID: ref.artifactID, partIndex: 0, bytes: bytes)) }
        let snapshot = DerivationSourceSnapshot(revision: work.sourceRevision, text: source.content,
            eligible: source.isFactExtractionSource)
        let policy = DerivationAcceptancePolicy(taskID: taskID, semanticRecipeID: semanticRecipeID,
            catalogID: catalogID, targetPolicyRevision: targetPolicyRevision,
            qualityRanks: [publicationProfile: publicationRank],
            // The drain publishes under the estate's active recipe, so it breaks
            // equal-rank ties for its own result.
            activeProviderRecipeID: recipeID)
        let preparation = try await derivations.prepare(resultID: result.resultID, source: snapshot,
            policy: policy, validateArtifacts: { result, artifacts, snapshot in
                guard result.artifactRefs.count == 1, let payload = artifacts["facts-v1"],
                      result.artifactRefs[0].kind == "kg-facts.v1",
                      payload == bytes,
                      let decoded = try? JSONDecoder().decode([KGFact].self, from: payload) else { return false }
                let sourceBytes = Array(snapshot.text.utf8)
                return decoded.allSatisfy { fact in
                    guard fact.sourceDrawerID == snapshot.revision.sourceID,
                          fact.sourceDigest == sourceDigest,
                          fact.evidenceStartUTF8Byte >= 0,
                          fact.evidenceEndUTF8Byte > fact.evidenceStartUTF8Byte,
                          fact.evidenceEndUTF8Byte <= sourceBytes.count else { return false }
                    return Data(sourceBytes[fact.evidenceStartUTF8Byte..<fact.evidenceEndUTF8Byte])
                        == Data(fact.evidenceQuote.utf8)
                }
            })
        guard preparation.disposition == .ready, let prepared = preparation.prepared else {
            throw DerivationStoreError.invalid(preparation.reason ?? "fact result not ready")
        }
        let context = FactDerivationPublicationContext(resultID: result.resultID,
            workKeyDigest: try work.digest(), sourceRevisionDigest: try work.sourceRevision.digest(),
            expectedContentKind: source.contentKind.rawValue)
        return try await store.publishExtractedFacts(sourceID: source.id, expectedContent: source.content,
            recipeID: recipeID, facts: facts, now: now, derivation: context,
            acceptDerivation: { rows, guardSource in
                let decided = guardVerdict(guardSource, source)
                guard decided == .passed else { verdict.set(decided); return .refuse }
                let state = State(rawValue: Int(guardSource.adjectiveBitmap & stateFieldMask))
                let current = DerivationSourceSnapshot(revision: SourceRevision(estateID: estateID,
                    sourceID: guardSource.sourceID,
                    contentDigest: DerivationIdentity.contentDigest(guardSource.content),
                    contextRevision: "content-kind:\(guardSource.contentKind)"),
                    text: guardSource.content,
                    // Only declared Cluster A or superseded sources retain evidence.
                    eligible: state?.isClusterA == true || state == .superseded)
                switch try await DerivationStore.commit(prepared, currentSource: current,
                    rowStore: rows) {
                case .accepted: return .publish
                case .retained: return .retainExisting
                default: return .refuse
                }
            })
    }
}
