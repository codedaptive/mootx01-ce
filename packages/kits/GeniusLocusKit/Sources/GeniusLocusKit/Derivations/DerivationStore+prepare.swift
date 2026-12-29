import Foundation
import FactExtractionKit
import PersistenceKit

extension DerivationStore {
    /// Missing source/parts wait. The current source and access are supplied by
    /// GLK's governed source reader, then rechecked inside final publication.
    public func prepare(resultID: String, source: DerivationSourceSnapshot?,
                        policy: DerivationAcceptancePolicy, validateArtifacts: DerivationArtifactValidator? = nil) async throws -> DerivationPreparation {
        guard let result = try await result(id: resultID) else { return .init(disposition: .waiting, reason: "missing_result") }
        guard let source else { return .init(disposition: .waiting, reason: "missing_source") }
        if let disposition = Self.sourceDisposition(result, source) { return .init(disposition: disposition, reason: "source_not_current") }
        let work = result.workKey
        guard work.taskID == policy.taskID, work.semanticRecipeID == policy.semanticRecipeID,
              work.catalogID == policy.catalogID, work.targetPolicyRevision == policy.targetPolicyRevision,
              let rank = policy.qualityRanks[result.qualityProfileID] else {
            return .init(disposition: .refused, reason: "unqualified_policy")
        }
        let sourceBytes = source.text.utf8.count
        // A chunk qualification (a negative over one source chunk) and template
        // selection (a routing receipt) do not cover the whole source and are
        // accepted on their own scope rules. Chunk qualifications are written by
        // `FactQualificationDerivation.publishExclusions`; no template selection is written here.
        let classifier = work.taskID == FactQualificationDerivation.taskID
            && work.semanticRecipeID == FactQualificationDerivation.semanticRecipeID
            && work.catalogID == FactShapeCatalog.catalogID && result.artifactRefs.isEmpty
        let scopedNegative = classifier && result.outcome == .filteredNegative
            && result.coverage.qualificationScope(sourceUTF8ByteCount: sourceBytes) != nil
        let templateSelection = classifier && result.outcome == .completeEmpty
            && result.coverage.templateSelectionScope(sourceUTF8ByteCount: sourceBytes) != nil
        if result.coverage.reason.map({ ReceivedText.stripPrefix($0, "template-selection-v1:") != nil }) == true,
           !templateSelection {
            return .init(disposition: .invalid, reason: "invalid_template_selection")
        }
        guard templateSelection || scopedNegative
                || result.coverage.validates(sourceUTF8ByteCount: sourceBytes, outcome: result.outcome),
              result.artifactRefs.allSatisfy({ !$0.artifactID.isEmpty && !$0.kind.isEmpty && $0.contractVersion > 0 &&
                  $0.byteCount >= 0 && $0.partCount > 0 && DerivationIdentity.isDigest($0.digest) }) else {
            return .init(disposition: .invalid, reason: "invalid_coverage_or_artifact")
        }
        let qualifiedNegative = scopedNegative || result.outcome == .filteredNegative && work.taskID == "fact-qualification"
            && work.catalogID == FactShapeCatalog.catalogID
            && result.artifactRefs.isEmpty
            && result.coverage.complete && result.coverage.omittedRanges.isEmpty
            && Set(result.coverage.requestedShapeIDs) == Set(FactShapeCatalog.shapes.map(\.id))
        let partialFacts = result.outcome == .partial && work.taskID == FactDerivationAdapter.taskID
            && work.semanticRecipeID == FactDerivationAdapter.typedSemanticRecipeID
            && result.artifactRefs.count == 1 && result.artifactRefs[0].kind == "kg-canonical-facts.v1"
        guard result.outcome == .completeWithResults || result.outcome == .completeEmpty || qualifiedNegative || partialFacts else {
            return .init(disposition: .retained, reason: "incomplete_attempt")
        }
        guard qualifiedNegative || (result.outcome == .completeEmpty) == result.artifactRefs.isEmpty else {
            return .init(disposition: .invalid, reason: "outcome_artifact_mismatch")
        }
        let parts = try await storage.rowStore.query(table: "derivation_result_parts",
            where: Self.equals("derivation_result_parts", "result_id", resultID), orderBy: [], limit: nil, offset: nil)
        let refs = Dictionary(uniqueKeysWithValues: result.artifactRefs.map { ($0.artifactID, $0) })
        guard parts.allSatisfy({ row in
            guard let artifact = Self.text(row, "artifact_id"), let ref = refs[artifact], let index = Self.integer(row, "part_index") else { return false }
            return index >= 0 && index < Int64(ref.partCount)
        }) else { return .init(disposition: .invalid, reason: "unexpected_part") }
        var artifacts: [String: Data] = [:]
        for ref in result.artifactRefs {
            let matching = parts.filter { Self.text($0, "artifact_id") == ref.artifactID }
                .sorted { (Self.integer($0, "part_index") ?? -1) < (Self.integer($1, "part_index") ?? -1) }
            guard matching.count == ref.partCount else { return .init(disposition: .waiting, reason: "missing_parts") }
            var bytes = Data()
            for (index, row) in matching.enumerated() {
                guard Self.integer(row, "part_index") == Int64(index), let payload = Self.blob(row, "payload"),
                      Self.text(row, "digest") == DerivationIdentity.rawDigest(payload) else {
                    return .init(disposition: .invalid, reason: "invalid_part")
                }
                bytes.append(payload)
            }
            guard bytes.count == ref.byteCount, DerivationIdentity.rawDigest(bytes) == ref.digest else {
                return .init(disposition: .invalid, reason: "artifact_digest_mismatch")
            }
            artifacts[ref.artifactID] = bytes
        }
        if !artifacts.isEmpty {
            guard let validateArtifacts, try validateArtifacts(result, artifacts, source) else {
                return .init(disposition: .invalid, reason: "artifact_contract_rejected")
            }
        }
        return .init(disposition: .ready, prepared: .init(result: result, artifacts: artifacts, qualityRank: rank,
            activeProviderRecipeID: policy.activeProviderRecipeID))
    }
}
