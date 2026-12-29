import CryptoKit
import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitTestSupport
@testable import FactExtractionKitProviders
import ModelRuntimeKit

extension FactFinderPackageIntegrationTests {
    @Test("a two-variant package loads and routes: every candidate in exactly one bin, bins 1 and 3 empty")
    func aTwoVariantPackageRoutesWithoutAlternatives() async throws {
        let directory = try Self.package(edits: try Self.twoVariantEdits())
        defer { try? FileManager.default.removeItem(at: directory) }
        let package = try FactFinderPackage(directory: directory, runtime: "gliclass-coreai")
        let variantIDs: [[String]] = package.finders.map { (finder: FactFinderPackage.Finder) -> [String] in finder.variants.map(\.id) }
        let expectedVariantIDs: [[String]] = [["fact_gliclass_plain"], ["factoid_arctic_plain"]]
        #expect(variantIDs == expectedVariantIDs)
        let seedNames: [String] = package.members.map(\.seed.name)
        let expectedSeedNames: [String] = ["fact_gliclass_plain_s42", "factoid_arctic_plain_s42"]
        #expect(seedNames == expectedSeedNames)
        // fact: event, GLiClass 0.75 on span 0 (byte 159, cut 128) passes alone: bin 2; purchase scores 0.
        // factoid: age, Arctic 0.875 on span 0 passes alone: bin 2; birthday scores 0. With no alternative
        // anywhere, no candidate can reach bin 1 or bin 3.
        let a = "x <<EOF age", b = "age two"
        let values: [String: [String: [String: Double]]] = [
            "fact_gliclass_plain_s42": ["x < <EOF age": ["event": 0.75, "purchase": 0.0], b: ["event": 0.125, "purchase": 0.0]],
            "factoid_arctic_plain_s42": [a: ["age": 0.875, "birthday": 0.0], b: ["age": 0.25, "birthday": 0.0]],
        ]
        let stub = StubMembers(values)
        let finders = try RuntimeFactFinders(package: package) { try await stub.classify($0, $1, $2) }
        #expect(finders.findPasses == 2)
        var passes: [FactSelectorPass] = []
        for pass in 0..<finders.findPasses { passes.append(try await finders.findPass(pass, spans: [a, b])) }
        let explained = try finders.routeExplained(spans: [a, b], passes: passes)
        let expectedEntries: [FactRoutedFinding] = [
            FactRoutedFinding(span: 0, finding: FactTemplateFinding(template: "event", confidence: 0.75)),
            FactRoutedFinding(span: 0, finding: FactTemplateFinding(template: "age", confidence: 0.875)),
        ]
        #expect(explained.entries == expectedEntries)
        let finderNames: [String] = explained.groups.map(\.finder)
        let expectedFinderNames: [String] = ["fact", "factoid"]
        #expect(finderNames == expectedFinderNames)
        let factBins: [String: Int?] = ["event": 2, "purchase": nil]
        let factoidBins: [String: Int?] = ["age": 2, "birthday": nil]
        #expect(explained.groups[0].output.bins == factBins)
        #expect(explained.groups[1].output.bins == factoidBins)
        for group in explained.groups {
            let output: FactRouterOutput = group.output
            // Bins 1 and 3 are empty; each sent template is in exactly one bin's bitmap.
            let outerBinsEmpty: Bool = output.bitmaps[0] == 0 && output.bitmaps[2] == 0
            #expect(outerBinsEmpty, "\(group.finder)")
            let binnedTemplates: [Int] = output.bins.values.compactMap { (bin: Int?) -> Int? in bin }
            #expect(binnedTemplates.allSatisfy { (bin: Int) -> Bool in bin == 2 }, "\(group.finder)")
            #expect(output.send.allSatisfy { (sent: FactRoutedTemplate) -> Bool in sent.bin == 2 }, "\(group.finder)")
            let bitmapBits: Int = output.bitmaps.map(\.nonzeroBitCount).reduce(0) { (sum: Int, bits: Int) -> Int in sum + bits }
            #expect(bitmapBits == output.send.count, "\(group.finder)")
        }
    }

    @Test("each seed member is one pass over the record, and the router routes the record")
    func theRouterRoutesARecord() async throws {
        let directory = try Self.package()
        defer { try? FileManager.default.removeItem(at: directory) }
        let package = try FactFinderPackage(directory: directory, runtime: "gliclass-coreai")
        // Every cut is byte 128, the byte of 0.5; every template trusts its finder's GLiClass variant.
        // fact: event, the trusted variant 0.25 / 0.125 (below), Arctic 0.9375 on span 1: bin 3 on the trusted
        // best span 0; purchase: nothing passes. factoid: age, the trusted seed mean (0.25, 0.5) passes on
        // span 1 and Arctic 0.875 agrees: bin 1; birthday, the trusted 0.75 alone (span 0 first on the tie): bin 2.
        let a = "x <<EOF age", b = "age two"
        let values: [String: [String: [String: Double]]] = [
            "fact_gliclass_plain_s42": ["x < <EOF age": ["event": 0.25, "purchase": 0.0], b: ["event": 0.125, "purchase": 0.0]],
            "fact_arctic_plain_s42": [a: ["event": 0.0, "purchase": 0.25], b: ["event": 0.9375, "purchase": 0.25]],
            "factoid_gliclass_plain_s42": ["x < <EOF age": ["age": 0.25, "birthday": 0.75], b: ["age": 0.75, "birthday": 0.75]],
            "factoid_gliclass_plain_s43": ["x < <EOF age": ["age": 0.25, "birthday": 0.75], b: ["age": 0.25, "birthday": 0.75]],
            "factoid_arctic_plain_s42": [a: ["age": 0.875, "birthday": 0.0], b: ["age": 0.0, "birthday": 0.0]],
        ]
        let stub = StubMembers(values)
        let finders = try RuntimeFactFinders(package: package) {
            (member: String, kind: FactFinderMember, request: ClassificationRequest) async throws -> RuntimeClassification in
            try await stub.classify(member, kind, request)
        }
        #expect(finders.findPasses == 5)
        let routed = try await finders.find(spans: [a, b])
        let expectedRouted: [FactRoutedFinding] = [
            FactRoutedFinding(span: 0, finding: FactTemplateFinding(template: "event", confidence: 0.25)),
            FactRoutedFinding(span: 1, finding: FactTemplateFinding(template: "age", confidence: 0.5)),
            FactRoutedFinding(span: 0, finding: FactTemplateFinding(template: "birthday", confidence: 0.75))]
        #expect(routed == expectedRouted)
        let requests = await stub.requests
        // Pass by pass: each member reads both spans before the next member runs.
        let expectedMembers: [String] = ["fact_gliclass_plain_s42", "fact_gliclass_plain_s42", "fact_arctic_plain_s42",
            "fact_arctic_plain_s42", "factoid_gliclass_plain_s42", "factoid_gliclass_plain_s42",
            "factoid_gliclass_plain_s43", "factoid_gliclass_plain_s43", "factoid_arctic_plain_s42", "factoid_arctic_plain_s42"]
        #expect(requests.map(\.member) == expectedMembers)
        // GLiClass reads the rewritten span over the label texts in canonical order; Arctic the span as written.
        #expect(requests[4].request.text == "x < <EOF age")
        let expectedLabels: [RuntimeLabel] = [RuntimeLabel(id: "age", text: "age: the stated age of a person in years"),
                                              RuntimeLabel(id: "birthday", text: "birthday: the date of a person's birthday")]
        #expect(requests[4].request.labels == expectedLabels)
        #expect(requests[8].request.text == a)
        let expectedArcticLabels: [String] = ["categories/birthday", "categories/age"]
        #expect(requests[8].request.labels.map(\.id) == expectedArcticLabels)
        // A pass list that is not one probability pass per member over every span is refused.
        let mismatch: FactExtractionError = .invalidRequest("selector pass contract mismatch")
        let passes: [FactSelectorPass] = [.lists([[]])]
        #expect(throws: mismatch) {
            try finders.route(spans: [a], passes: passes)
        }
        let spans = try await finders.split(text: "age. age", maximumContentTokens: 510)
        #expect(spans.map(\.text).joined() == "age. age")
    }
}
