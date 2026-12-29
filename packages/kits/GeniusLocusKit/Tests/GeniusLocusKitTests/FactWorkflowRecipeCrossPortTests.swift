import FactExtractionKit
import Foundation
import Testing
@testable import GeniusLocusKit

/// The extraction recipe id's injective encoding: the shared fixture
/// `P14-fact-workflow-recipe.json` pins the bytes each port writes over one set
/// of inputs, and its collision groups name inputs that must give different
/// ids. The two ports' bytes differ by design (Rust's recipe names behaviours
/// and a qualifier template catalog Swift lacks). Rust twin:
/// `fact_extraction_workflow::recipe_tests`.
@Suite("Fact workflow recipe id across ports")
struct FactWorkflowRecipeCrossPortTests {
    private struct FixtureQualifier: FactQualifier {
        let packageID: String, providerRecipeID: String, taskRecipeID: String
        let executionIdentity: String?
        func qualify(_ request: FactQualificationRequest) async throws -> FactQualificationResult {
            Issue.record("the recipe id never runs the qualifier")
            throw CancellationError()
        }
    }

    private struct Case: Decodable {
        struct Spec: Decodable {
            let providerId, modelId, modelVersion, schemaVersion: String
            let maximumInputCharacters, maximumFactsPerSource: Int
        }
        struct Qualifier: Decodable {
            let packageId, providerRecipeId, taskRecipeId: String
            let executionIdentity: String?
        }
        struct Policy: Decodable {
            let mode: String, profileId: String, qualifiedForFiltering: Bool, languages: [String]
            let positiveThreshold, negativeThreshold: Double
        }
        let name: String, spec: Spec, executionIdentity: String?, capabilities: [FactShapeCapability]?
        let qualifier: Qualifier?, policy: Policy?, languageHint: String?
        let swiftSource: String, swiftDigest: String, sameAs: String?
    }
    private struct File: Decodable { let cases: [Case]; let collisionGroups: [[String]] }

    private func source(_ item: Case) throws -> Data {
        let spec = FactExtractorModelSpec(providerID: item.spec.providerId, modelID: item.spec.modelId,
            modelVersion: item.spec.modelVersion, schemaVersion: item.spec.schemaVersion,
            extractorKind: .specializedModel, maximumInputCharacters: item.spec.maximumInputCharacters,
            maximumFactsPerSource: item.spec.maximumFactsPerSource)
        let qualifier = item.qualifier.map { FixtureQualifier(packageID: $0.packageId,
            providerRecipeID: $0.providerRecipeId, taskRecipeID: $0.taskRecipeId, executionIdentity: $0.executionIdentity) }
        let policy = try item.policy.map { FactQualificationPolicy(mode: try #require(FactQualificationMode(rawValue: $0.mode)),
            profileID: $0.profileId, qualifiedForFiltering: $0.qualifiedForFiltering, languages: $0.languages,
            positiveThreshold: $0.positiveThreshold, negativeThreshold: $0.negativeThreshold) }
        let bytes = GeniusLocusKit.factWorkflowRecipeSource(spec: spec, executionIdentity: item.executionIdentity,
            capabilities: item.capabilities, qualifier: qualifier, policy: policy, languageHint: item.languageHint)
        let id = GeniusLocusKit.factWorkflowRecipe("base", spec: spec, executionIdentity: item.executionIdentity,
            capabilities: item.capabilities, qualifier: qualifier, policy: policy, languageHint: item.languageHint)
        #expect(id == "base|fact-workflow-v2|" + item.swiftDigest, "\(item.name)")
        return bytes
    }

    @Test("every fixture case writes the pinned Swift bytes; the old collisions are distinct ids")
    func everyFixtureCaseMatches() throws {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Fixtures/adr032033/P14-fact-workflow-recipe.json")
        let file = try JSONDecoder().decode(File.self, from: Data(contentsOf: url))
        #expect(file.cases.count >= 16 && file.collisionGroups.count >= 4)
        var digests: [String: String] = [:]
        var seen = Set<String>()
        for item in file.cases {
            let bytes = try source(item)
            // Compared as bytes: `String ==` would equate canonically
            // equivalent spellings that the encoding keeps apart.
            #expect(Array(bytes) == Array(item.swiftSource.utf8),
                    "\(item.name): writes \(String(decoding: bytes, as: UTF8.self))")
            #expect(DerivationIdentity.rawDigest(bytes) == item.swiftDigest, "\(item.name)")
            digests[item.name] = item.swiftDigest
            if let same = item.sameAs {
                #expect(digests[same] == item.swiftDigest, "\(item.name) equals \(same)")
            } else {
                #expect(seen.insert(item.swiftDigest).inserted, "\(item.name): two cases share an id")
            }
        }
        for group in file.collisionGroups {
            let ids = group.compactMap { digests[$0] }
            #expect(ids.count == group.count && Set(ids).count == ids.count, "\(group) collide")
        }
    }
}
