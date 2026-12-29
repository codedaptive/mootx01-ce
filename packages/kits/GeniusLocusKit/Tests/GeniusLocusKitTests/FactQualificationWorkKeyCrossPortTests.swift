import FactExtractionKit
import Foundation
import Testing
@testable import GeniusLocusKit

/// The whole-source qualification work key's injective encoding: the shared fixture
/// `P14-qualification-work-key.json` pins its bytes in both ports, and a
/// seeded property test shows that the bytes decode back to exactly their
/// inputs, so two different inputs never share a key. Rust twin:
/// `fact_qualification_derivation::work_key_tests`.
@Suite("Qualification work key across ports")
struct FactQualificationWorkKeyCrossPortTests {
    private struct FixtureQualifier: FactQualifier {
        let packageID: String, providerRecipeID: String, taskRecipeID: String
        let executionIdentity: String?
        func qualify(_ request: FactQualificationRequest) async throws -> FactQualificationResult {
            Issue.record("the work key never runs the qualifier")
            throw CancellationError()
        }
    }

    private struct Case: Decodable {
        struct Qualifier: Decodable {
            let packageId, providerRecipeId, taskRecipeId: String
            let executionIdentity: String?
        }
        struct Policy: Decodable {
            let mode: String, profileId: String, qualifiedForFiltering: Bool, languages: [String]
            let positiveThreshold, negativeThreshold: Double
        }
        let name: String, qualifier: Qualifier, policy: Policy, languageHint: String?
        let policySource: String, targetPolicyRevision: String
    }

    @Test("every fixture case writes the pinned policy-source bytes and revision")
    func everyFixtureCaseMatches() throws {
        struct File: Decodable { let catalogDigest: String; let cases: [Case] }
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Fixtures/adr032033/P14-qualification-work-key.json")
        let file = try JSONDecoder().decode(File.self, from: Data(contentsOf: url))
        #expect(file.catalogDigest == FactShapeCatalog.digest)
        #expect(file.cases.count >= 13)
        var revisions = Set<String>()
        let revision = SourceRevision(estateID: "estate", sourceID: "source", contentDigest: "content",
                                      contextRevision: "content-kind:0")
        for item in file.cases {
            let qualifier = FixtureQualifier(packageID: item.qualifier.packageId,
                providerRecipeID: item.qualifier.providerRecipeId, taskRecipeID: item.qualifier.taskRecipeId,
                executionIdentity: item.qualifier.executionIdentity)
            let policy = FactQualificationPolicy(mode: try #require(FactQualificationMode(rawValue: item.policy.mode)),
                profileID: item.policy.profileId, qualifiedForFiltering: item.policy.qualifiedForFiltering,
                languages: item.policy.languages, positiveThreshold: item.policy.positiveThreshold,
                negativeThreshold: item.policy.negativeThreshold)
            let bytes = FactQualificationDerivation.policySource(qualifier: qualifier, policy: policy,
                                                                  languageHint: item.languageHint)
            // Compared as bytes: `String ==` would equate canonically
            // equivalent spellings that the encoding keeps apart.
            #expect(Array(bytes) == Array(item.policySource.utf8),
                    "\(item.name): writes \(String(decoding: bytes, as: UTF8.self))")
            let work = FactQualificationDerivation.workKey(revision: revision, qualifier: qualifier, policy: policy,
                                                           languageHint: item.languageHint)
            #expect(Array(work.targetPolicyRevision.utf8) == Array(item.targetPolicyRevision.utf8), "\(item.name)")
            #expect(revisions.insert(work.targetPolicyRevision).inserted, "\(item.name): two cases share a key")
        }
    }

    /// Inputs drawn from the characters that broke the `|` join (`|` `,`),
    /// JSON's own specials (`"` `\` `/` and control characters), non-ASCII
    /// with two spellings of one letter, and the empty string. Each policy
    /// source decodes back to its twelve parts exactly, missing as null and
    /// the languages in byte order, and no two distinct inputs share bytes.
    @Test("the policy source decodes back to its inputs, so no two inputs collide")
    func policySourceDecodesBackToItsInputs() throws {
        let pieces = ["a", "|", ",", "/", "\"", "\\", "\n", "\u{1}", "\u{e9}", "e\u{301}", "\u{7f}"]
        var state: UInt64 = 0x2531_2a1d
        func next(_ bound: UInt64) -> UInt64 {
            state = state &* 6364136223846793005 &+ 1442695040888963407
            return (state >> 33) % bound
        }
        func word() -> String { (0..<next(4)).map { _ in pieces[Int(next(UInt64(pieces.count)))] }.joined() }
        // The decoded parts, compared as bytes (`String ==` would merge the
        // two spellings of é).
        func bytes(_ value: Any) -> [[UInt8]?] {
            (value as? [Any] ?? []).map { item -> [UInt8]? in
                if item is NSNull { return nil }
                if let text = item as? String { return Array(text.utf8) }
                if let list = item as? [String] { return Array(list.joined(separator: "\u{0}|").utf8) + [1] }
                if let flag = item as? Bool { return [flag ? 1 : 0] }
                return [2]
            }
        }
        var seen: [Data: [[UInt8]?]] = [:]
        for _ in 0..<3000 {
            var parts = (0..<4).map { _ in word() }
            let execution = next(3) > 0 ? parts.removeLast() : nil
            let languages = (0..<next(4)).map { _ in word() }
            let hint = next(3) > 0 ? word() : nil
            let qualified = next(2) == 1
            let qualifier = FixtureQualifier(packageID: parts[0], providerRecipeID: parts[1], taskRecipeID: parts[2],
                                             executionIdentity: execution)
            let policy = FactQualificationPolicy(mode: .filter, profileID: word(), qualifiedForFiltering: qualified,
                languages: languages, positiveThreshold: 0.75, negativeThreshold: 0.25)
            let data = FactQualificationDerivation.policySource(qualifier: qualifier, policy: policy, languageHint: hint)
            let decoded = try JSONSerialization.jsonObject(with: data, options: [.fragmentsAllowed])
            let sorted = languages.sorted { $0.utf8.lexicographicallyPrecedes($1.utf8) }
            let expected: [Any] = [parts[0], parts[1], parts[2], execution.map { $0 as Any } ?? NSNull(),
                FactShapeCatalog.digest, policy.profileID, "filter", qualified, sorted,
                hint.map { $0 as Any } ?? NSNull(), "3fe8000000000000", "3fd0000000000000"]
            #expect(bytes(decoded) == bytes(expected))
            #expect((decoded as? [Any])?.count == 12)
            if let earlier = seen.updateValue(bytes(expected), forKey: data) {
                #expect(earlier == bytes(expected), "two distinct inputs share one policy source")
            }
        }
        #expect(seen.count > 1000)
    }
}
