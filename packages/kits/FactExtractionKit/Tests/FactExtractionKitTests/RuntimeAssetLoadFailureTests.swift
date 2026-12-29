import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitProviders
import ModelRuntimeKit

@Suite struct RuntimeAssetLoadFailureTests {
    @Test func invalidGliclassTokenizerIsAssetMismatch() throws {
        let directory = try RuntimeAssetFixtures.memberPackage()
        defer { try? FileManager.default.removeItem(at: directory) }
        let tokenizer = directory.appendingPathComponent("tokenizer.json")
        try Data("{}".utf8).write(to: tokenizer)
        #expect(throws: RuntimeFailure.assetMismatch) {
            _ = try GliclassPromptEncoder(tokenizerURL: tokenizer)
        }
    }
}
