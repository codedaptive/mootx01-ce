import Foundation
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders

@Suite struct FactFinderPackageSpanBudgetIntegrationTests {
    @Test func spanBudget2046PackageSplitsAndSelectsGraphs() async throws {
        let cases = try #require(try FactFinderPackageIntegrationTests.packageVector()["cases"] as? [[String: Any]])
        let item = try #require(cases.first { $0["name"] as? String == "span_budget_2046" })
        let directory = try FactFinderPackageIntegrationTests.package(edits: try #require(item["edits"] as? [[String: Any]]))
        defer { try? FileManager.default.removeItem(at: directory) }
        let package = try FactFinderPackage(directory: directory, runtime: "gliclass-coreai")
        #expect(package.spanBudget == 2046)
        let lengths = try #require(package.finders[0].variants[1].seeds[0].arctic?.sequenceLengths)
        let stub = FactFinderPackageIntegrationTests.StubMembers([:])
        let finders = try RuntimeFactFinders(package: package) { try await stub.classify($0, $1, $2) }
        // Each "age" is one content piece in the package's vocab.txt.
        for (count, graph) in [(1000, 2048), (510, 512)] {
            let text = Array(repeating: "age", count: count).joined(separator: " ")
            let spans = try await finders.split(text: text, maximumContentTokens: package.spanBudget)
            let span = try #require(spans.count == 1 ? spans.first : nil)
            #expect(span.text == text)
            #expect(span.startScalar == 0)
            #expect(span.endScalar == text.unicodeScalars.count)
            let contentTokens = span.text.split(separator: " ").count
            #expect(contentTokens == count)
            #expect(ArcticGraphForm.graphLength(tokens: contentTokens + 2, lengths: lengths) == graph)
        }
        await #expect(throws: FactExtractionError.invalidRequest("invalid selector token budget")) {
            try await finders.split(text: "age", maximumContentTokens: 2047)
        }
    }
}
