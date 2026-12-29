import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import Testing

extension P09FactQualificationTests {
    var groupingSpec: FactExtractorModelSpec {
        FactExtractorModelSpec(providerID: "fixture", modelID: "tiny", modelVersion: "fixture",
            schemaVersion: "typed-kgfacts-v1", extractorKind: .specializedModel,
            maximumInputCharacters: 12000, maximumFactsPerSource: 16)
    }
    func groupedRequest(maximumFacts: Int = 8, deadline: Int64? = nil) -> ShapedFactRequest {
        let source = "Jack's birthday is June 20. Jacke works at Acme."
        let raw = FactExtractionRequest(sourceID: "grouped", sourceDigest: "fixture-digest", sourceText: source,
            eligibleSourceSpans: [.init(start: 0, end: source.unicodeScalars.count,
                startUTF8Byte: 0, endUTF8Byte: source.utf8.count)], maximumFacts: maximumFacts)
        return ShapedFactRequest(request: raw,
            sourceRevision: .init(estateID: "fixture", sourceID: raw.sourceID, contentDigest: raw.sourceDigest, contextRevision: "1"),
            shapeIDs: [], languageHint: "en", workBudget: .init(maximumInputTokens: 6144,
                maximumChunks: 1, maximumFacts: maximumFacts, deadlineUnixMilliseconds: deadline))
    }
    static func templateKeys(_ prompt: String) throws -> Set<String> {
        let start = try #require(prompt.range(of: "### Template:\n")?.upperBound)
        let end = try #require(prompt.range(of: "\n### Text:", range: start..<prompt.endIndex)?.lowerBound)
        let object = try #require(JSONSerialization.jsonObject(with: Data(prompt[start..<end].utf8)) as? [String: Any])
        return Set(object.keys)
    }
    static func groupOutput(_ prompt: String, invalidOccupation: Bool = false,
                            omitPreferences: Bool = false, allowCombined: Bool = false) throws -> String {
        if !allowCombined, try templateKeys(prompt).count > 3 { throw FactExtractionError.needsSubdivision("fixture output budget") }
        var output = Dictionary(uniqueKeysWithValues: try templateKeys(prompt).map { ($0, [[String: String]]()) })
        if output["birthdays"] != nil { output["birthdays"] = [["person": "Jack", "date": "June 20"]] }
        if output["employment"] != nil { output["employment"] = [["person": "Jacke", "employer": "Acme"]] }
        if invalidOccupation, output["occupations"] != nil { output["occupations"] = [["person": "Jacke", "occupation": "work"]] }
        if omitPreferences { output.removeValue(forKey: "preferences") }
        return String(decoding: try JSONEncoder().encode(output), as: UTF8.self)
    }
}

actor P09GroupPrompts {
    private var prompts: [String] = []
    func append(_ prompt: String) { prompts.append(prompt) }
    func values() -> [String] { prompts }
}

struct P09Fixture: Decodable {
    struct Source: Decodable {
        let estateID: String, sourceID: String, text: String, digest: String, contextRevision: String
        let eligibleSpans: [FactSourceSpan]
    }
    struct Row: Decodable {
        let id: String, mode: String, language: String
        let qualified: Bool, truncated: Bool
        let defaultScore: Double, scores: [String: Double]
        let scoreMutation: String, identityMutation: String
        let coveredSpans: [FactSourceSpan]
        let failure: String?
        let expectedDisposition: String, expectedRoute: String
        let expectedCoverageComplete: Bool
    }
    let catalogID: String, catalogDigest: String, catalogVersion: Int
    let shapeIDs: [String], source: Source
    let packageID: String, providerRecipeID: String, taskRecipeID: String, policyProfileID: String
    let positiveThreshold: Double, negativeThreshold: Double
    let selectedShapeIDs: [String], selectedPredicates: [String], cases: [Row]

    static func load() throws -> Self {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Conformance/p09_qualification.json")
        return try JSONDecoder().decode(Self.self, from: Data(contentsOf: url))
    }
    func request(sourceDigest: String? = nil, contextRevision: String? = nil,
                 language: String = "en", packageID: String? = nil,
                 providerRecipe: String? = nil, taskRecipe: String? = nil,
                 catalogVersion: Int? = nil, catalogDigest: String? = nil) -> FactQualificationRequest {
        let digest = sourceDigest ?? source.digest
        let raw = FactExtractionRequest(sourceID: source.sourceID, sourceDigest: digest,
            sourceText: source.text, eligibleSourceSpans: source.eligibleSpans, maximumFacts: 8)
        let revision = FactSourceRevision(estateID: source.estateID, sourceID: source.sourceID,
            contentDigest: digest, contextRevision: contextRevision ?? source.contextRevision)
        let shaped = ShapedFactRequest(request: raw, sourceRevision: revision, catalogID: catalogID,
            shapeIDs: shapeIDs, languageHint: language, attribution: "user", sourceContext: "current",
            workBudget: FactWorkBudget(maximumInputTokens: 1024, maximumChunks: 2, maximumFacts: 8))
        return FactQualificationRequest(source: shaped, packageID: packageID ?? self.packageID,
            providerRecipeID: providerRecipe ?? providerRecipeID, taskRecipeID: taskRecipe ?? taskRecipeID,
            catalogVersion: catalogVersion ?? self.catalogVersion, catalogDigest: catalogDigest ?? self.catalogDigest)
    }
    func policy(_ row: Row) -> FactQualificationPolicy {
        FactQualificationPolicy(mode: row.mode == "shadow" ? .shadow : .filter,
            profileID: policyProfileID, qualifiedForFiltering: row.qualified, languages: ["en"],
            positiveThreshold: positiveThreshold, negativeThreshold: negativeThreshold)
    }
    func result(_ row: Row, _ request: FactQualificationRequest) -> Result<FactQualificationResult, FactExtractionError> {
        if let failure = row.failure {
            return .failure(failure == "timedOut" ? .timedOut("fixture") : .inferenceFailed("fixture"))
        }
        var scores = shapeIDs.map { FactQualificationScore(shapeID: $0, score: row.scores[$0] ?? row.defaultScore) }
        switch row.scoreMutation {
        case "reverse": scores.reverse()
        case "drop_last": scores.removeLast()
        case "duplicate": scores.append(scores[0])
        case "unknown": scores[0] = FactQualificationScore(shapeID: "pet_name", score: 0.05)
        default: break
        }
        return .success(makeResult(request, row: row, scores: scores))
    }
    func makeResult(_ request: FactQualificationRequest, row: Row,
                    scores: [FactQualificationScore]) -> FactQualificationResult {
        FactQualificationResult(
            inputIdentity: row.identityMutation == "input" ? "stale-input" : request.inputIdentity,
            packageID: row.identityMutation == "package" ? "other-package" : request.packageID,
            providerRecipeID: row.identityMutation == "providerRecipe" ? "other-recipe" : request.providerRecipeID,
            catalogID: row.identityMutation == "catalogID" ? "other-catalog" : catalogID,
            catalogVersion: row.identityMutation == "catalogVersion" ? catalogVersion + 1 : catalogVersion,
            catalogDigest: row.identityMutation == "catalogDigest" ? "other-digest" : catalogDigest,
            scores: scores, coveredSpans: row.coveredSpans, truncated: row.truncated)
    }
}
