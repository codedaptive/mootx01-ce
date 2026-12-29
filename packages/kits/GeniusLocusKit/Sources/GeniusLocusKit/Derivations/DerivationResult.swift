import Foundation

/// A received type (the envelope): a field added here or to a nested type is
/// classified in `ReceivedJSON` (`dictionaryPositions`, `identifierPositions`,
/// `integerPositions`, `textPositions`, `numberPositions`).
public struct DerivationResult: Codable, Sendable, Equatable {
    public let resultID: String
    public let resultDigest: String
    public let workKey: WorkKey
    public let producerDeviceID: String
    public let packageID: String
    public let providerRecipeID: String
    public let qualityProfileID: String
    public let outcome: DerivationOutcome
    public let coverage: DerivationCoverage
    public let artifactRefs: [DerivationArtifactRef]
    public let createdAt: Int64
    enum CodingKeys: String, CodingKey {
        case resultID = "resultId", resultDigest, workKey, producerDeviceID = "producerDeviceId"
        case packageID = "packageId", providerRecipeID = "providerRecipeId", qualityProfileID = "qualityProfileId"
        case outcome, coverage, artifactRefs, createdAt
    }
    public init(workKey: WorkKey, producerDeviceID: String, packageID: String,
                providerRecipeID: String, qualityProfileID: String, outcome: DerivationOutcome,
                coverage: DerivationCoverage, artifactRefs: [DerivationArtifactRef], createdAt: Int64) throws {
        guard Set(artifactRefs.map(\.artifactID)).count == artifactRefs.count else {
            throw DerivationStoreError.invalid("duplicate artifact identity")
        }
        // Every identifier the envelope carries must be ASCII: every receiver refuses a non-ASCII value at
        // these positions (`ReceivedJSON.identifierPositions`), so an envelope
        // holding one is refused here, when it is built, instead of being
        // written and then refused on this device's own read. `resultId`,
        // `resultDigest` (hex) and `outcome` (an enum) are ASCII by
        // construction.
        let revision = workKey.sourceRevision
        let identifiers: [(String, String)] = [
            ("producerDeviceId", producerDeviceID), ("packageId", packageID), ("providerRecipeId", providerRecipeID),
            ("qualityProfileId", qualityProfileID), ("workKey.taskId", workKey.taskID),
            ("workKey.semanticRecipeId", workKey.semanticRecipeID), ("workKey.catalogId", workKey.catalogID),
            ("workKey.targetPolicyRevision", workKey.targetPolicyRevision),
            ("workKey.sourceRevision.estateId", revision.estateID), ("workKey.sourceRevision.sourceId", revision.sourceID),
            ("workKey.sourceRevision.contentDigest", revision.contentDigest),
            ("workKey.sourceRevision.contextRevision", revision.contextRevision),
        ] + artifactRefs.flatMap { [("artifactRefs.artifactId", $0.artifactID), ("artifactRefs.kind", $0.kind),
                                    ("artifactRefs.digest", $0.digest)] }
            + coverage.requestedShapeIDs.map { ("coverage.requestedShapeIds", $0) }
            // A dictionary position's keys must be ASCII on every read
            // (`ReceivedJSON.dictionaryPositions`), so they are checked here too.
            + coverage.coveredRangesByShape.keys.sorted().map { ("coverage.coveredRangesByShape", $0) }
        if let refused = identifiers.first(where: { !$0.1.utf8.allSatisfy { $0 < 0x80 } }) {
            throw DerivationStoreError.invalid("non-ASCII identifier \(refused.0)")
        }
        let body = IdentityBody(workKey: workKey, producerDeviceId: producerDeviceID, packageId: packageID,
            providerRecipeId: providerRecipeID, qualityProfileId: qualityProfileID, outcome: outcome,
            coverage: coverage.normalized, artifactRefs: artifactRefs.sorted { $0.artifactID < $1.artifactID }, createdAt: createdAt)
        let digest = DerivationIdentity.digest(namespace: "moot.derivation-result.v1",
            canonicalData: try DerivationIdentity.canonicalData(body))
        self.resultID = try DerivationIdentity.resultID(digest: digest); self.resultDigest = digest; self.workKey = workKey
        self.producerDeviceID = producerDeviceID; self.packageID = packageID
        self.providerRecipeID = providerRecipeID; self.qualityProfileID = qualityProfileID
        self.outcome = outcome; self.coverage = body.coverage; self.artifactRefs = body.artifactRefs; self.createdAt = createdAt
    }
    public func validatesIdentity() throws -> Bool {
        let rebuilt = try Self(workKey: workKey, producerDeviceID: producerDeviceID, packageID: packageID,
            providerRecipeID: providerRecipeID, qualityProfileID: qualityProfileID, outcome: outcome,
            coverage: coverage, artifactRefs: artifactRefs, createdAt: createdAt)
        return self == rebuilt
    }

    private struct IdentityBody: Encodable {
        let workKey: WorkKey
        let producerDeviceId: String
        let packageId: String
        let providerRecipeId: String
        let qualityProfileId: String
        let outcome: DerivationOutcome
        let coverage: DerivationCoverage
        let artifactRefs: [DerivationArtifactRef]
        let createdAt: Int64
    }
}
