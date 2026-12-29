import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitProviders
import CorpusKitProviders
import ModelRuntimeKit
import FactExtractionKitTestSupport

@Suite struct ArcticSelectorFindTests {
    @Test(arguments: [
        (word: "hello", repetitions: 510, suffix: "", ids: 512, accepted: true),
        (word: "hello", repetitions: 511, suffix: "", ids: 513, accepted: false),
        (word: "[SEP]", repetitions: 170, suffix: "", ids: 512, accepted: true),
        (word: "[SEP]", repetitions: 170, suffix: " hello", ids: 513, accepted: false),
    ])
    func standaloneSelectorFindRefusesOver512Tokens(row: (word: String, repetitions: Int, suffix: String, ids: Int, accepted: Bool)) async throws {
        let (root, descriptor, _, manager, selector) = try arcticSelectorFixture(conformance: TemplateProjectionConformanceTests.conformance)
        defer { try? FileManager.default.removeItem(at: root) }
        let text = Array(repeating: row.word, count: row.repetitions).joined(separator: " ") + row.suffix
        let tokenizer = try WordPieceTokenizer(contentsOf: root.appendingPathComponent("vocab.txt"), vocabID: "selector-test", maxTokens: Int.max)
        #expect(tokenizer.tokenize(text).count == row.ids)
        if row.accepted {
            #expect(try await selector.find(text: text) == [FactTemplateFinding(template: "age", variant: "adult", confidence: 0.7)])
        } else {
            await #expect(throws: FactExtractionError.invalidRequest("selector source exceeds 512 tokens")) {
                _ = try await selector.find(text: text)
            }
            await #expect(throws: RuntimeFailure.unsupportedPackage) {
                try await manager.setPaused(false, packageID: descriptor.packageID)
            }
        }
    }

    @Test func standaloneSelectorFindListsTheRuntimesScores() async throws {
        let (root, descriptor, backend, manager, selector) = try arcticSelectorFixture(conformance: TemplateProjectionConformanceTests.conformance)
        defer { try? FileManager.default.removeItem(at: root) }
        #expect(try await selector.find(text: "hello") == [FactTemplateFinding(template: "age", variant: "adult", confidence: 0.7)])
        let request = try #require(await backend.request)
        #expect(request.labels.map(\.id) == ["categories/age", "variant__age/adult", "variant__age/child"])
        #expect(request.taskRecipe == "arctic-template-selector-v1")
        #expect(request.multiLabel && request.limit == 3)
        await backend.set(.incomplete)
        await #expect(throws: FactExtractionError.inferenceFailed("incomplete selector output")) { _ = try await selector.find(text: "hello") }
        #expect(await manager.unloadIfIdle(packageID: descriptor.packageID))
        await backend.set(.invalid)
        await #expect(throws: FactExtractionError.inferenceFailed("invalid selector probability")) { _ = try await selector.find(text: "hello") }
        #expect(await manager.unloadIfIdle(packageID: descriptor.packageID))
        await backend.set(.failure)
        await #expect(throws: FactExtractionError.unavailable("Arctic selector: unavailableBackend")) { _ = try await selector.find(text: "hello") }
        #expect(await manager.unloadIfIdle(packageID: descriptor.packageID))
        await backend.set(.limit)
        await #expect(throws: FactExtractionError.needsSubdivision("Arctic selector: requestLimitExceeded")) { _ = try await selector.find(text: "hello") }
        #expect(await manager.unloadIfIdle(packageID: descriptor.packageID))
    }
}
