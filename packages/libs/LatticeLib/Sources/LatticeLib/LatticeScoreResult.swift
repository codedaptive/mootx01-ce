// LatticeScoreResult.swift

import Foundation

/// The `fdc-score.v2` artifact. Its wire keys are the property names (no
/// `CodingKeys`): `packageID`, `providerRecipeID`, `catalogID`,
/// `policyProfileID` and `coverage.coveredLabelIDs`. Both ports decode each
/// other's artifact (shared fixture
/// `GeniusLocusKit/Tests/Fixtures/adr032033/P10-fdc-score-artifact.json`). A
/// renamed property here changes the wire key in this port only.
/// Each `rawScore` is written in `JSONEncoder`'s number form (`1`, `1e-05`),
/// so one score has one byte form and one digest across ports
/// (`canonical_data_swift_numbers` in GeniusLocusKit; shared fixture
/// `P10-fdc-score-numbers.json`).
/// GeniusLocusKit's derivation receiver decodes this type from another
/// device's bytes: a field added here or to a nested type is classified in
/// its received JSON positions (dictionary, identifier, integer, text or
/// number: Swift `ReceivedJSON`, Rust `received_json`).
public struct LatticeScoreResult: Codable, Sendable, Equatable {
    public let sourceRevision: String
    public let packageID: String
    public let providerRecipeID: String
    public let catalogID: String
    public let policyProfileID: String
    public let scores: [LatticeScore]
    public let coverage: LatticeScoreCoverage
    public let disposition: LatticeScoreDisposition

    public init(sourceRevision: String, packageID: String, providerRecipeID: String,
                catalogID: String, policyProfileID: String, scores: [LatticeScore],
                coverage: LatticeScoreCoverage, disposition: LatticeScoreDisposition) {
        self.sourceRevision = sourceRevision; self.packageID = packageID
        self.providerRecipeID = providerRecipeID; self.catalogID = catalogID
        self.policyProfileID = policyProfileID; self.scores = scores
        self.coverage = coverage; self.disposition = disposition
    }

    public static func validate(request: LatticeScoreRequest, packageID: String,
                                providerRecipeID: String, policyProfileID: String,
                                scores: [LatticeScore], coveredLabelIDs: [String],
                                inputTruncated: Bool) -> Self {
        let covered = Set(coveredLabelIDs)
        let known = Dictionary(uniqueKeysWithValues: request.catalog.labels.map { ($0.code, $0.labelID) })
        let complete = !inputTruncated && covered == Set(request.catalog.labels.map(\.labelID))
        let valid = !request.text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
            && request.keep > 0 && request.workBudget > 0
            && !scores.isEmpty && scores.count <= request.workBudget
            && Set(scores.map(\.code)).count == scores.count
            && scores.allSatisfy { score in
                guard let labelID = known[score.code] else { return false }
                return covered.contains(labelID) && score.rawScore.isFinite
                    && (score.scoreKind != .sigmoid || (0...1).contains(score.rawScore))
            }
            && covered.isSubset(of: Set(known.values))
        let disposition: LatticeScoreDisposition = !valid ? .abstained
            : complete ? .scored : .partial
        let ordered = valid ? Array(scores.sorted {
            $0.rawScore == $1.rawScore ? known[$0.code]! < known[$1.code]! : $0.rawScore > $1.rawScore
        }.prefix(max(0, request.keep))) : []
        return Self(sourceRevision: request.sourceRevision, packageID: packageID,
            providerRecipeID: providerRecipeID, catalogID: request.catalog.catalogID,
            policyProfileID: policyProfileID, scores: ordered,
            coverage: .init(requestedLabels: request.catalog.labels.count,
                coveredLabelIDs: coveredLabelIDs, inputTruncated: inputTruncated),
            disposition: disposition)
    }
}
