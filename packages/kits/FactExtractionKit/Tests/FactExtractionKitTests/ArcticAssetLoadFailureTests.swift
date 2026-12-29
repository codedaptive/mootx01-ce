#if os(macOS) && canImport(CoreAI)
import Foundation
import Synchronization
import Testing
import FactExtractionKit
import FactExtractionKitProviders
import ModelRuntimeKit
import ModelRuntimeKitProviders

@Suite struct ArcticAssetLoadFailureTests {
    @Test func invalidArcticStandaloneManifestIsAssetMismatch() async throws {
        let directory = try RuntimeAssetFixtures.standalonePackage()
        defer { try? FileManager.default.removeItem(at: directory) }
        try Data("{}".utf8).write(to: directory.appendingPathComponent("selector_manifest.json"))
        let descriptor = try RuntimeAssetFixtures.descriptor(directory, member: false)
        await #expect(throws: RuntimeFailure.assetMismatch) {
            _ = try await CoreAIArcticSelectorFactory(directory: directory).load(descriptor: descriptor)
        }
    }

    @Test func invalidArcticMemberManifestIsAssetMismatch() async throws {
        let directory = try RuntimeAssetFixtures.memberPackage()
        defer { try? FileManager.default.removeItem(at: directory) }
        try Data("{}".utf8).write(to: directory.appendingPathComponent("member_manifest.json"))
        let descriptor = try RuntimeAssetFixtures.descriptor(directory, member: true)
        #expect(throws: FactExtractionError.invalidRequest("invalid Arctic finder member")) {
            _ = try ArcticMemberManifest(directory: directory)
        }
        await #expect(throws: RuntimeFailure.assetMismatch) {
            _ = try await CoreAIArcticSelectorFactory(directory: directory).load(descriptor: descriptor)
        }
    }

    @Test func invalidArcticTemplateLibraryIsAssetMismatch() async throws {
        let directory = try RuntimeAssetFixtures.standalonePackage()
        defer { try? FileManager.default.removeItem(at: directory) }
        _ = try ArcticSelectorManifest(directory: directory)
        try Data("{}".utf8).write(to: directory.appendingPathComponent("templates/age.json"))
        let descriptor = try RuntimeAssetFixtures.descriptor(directory, member: false)
        #expect(throws: FactExtractionError.invalidRequest("selector template hash differs")) {
            _ = try ArcticSelectorManifest(directory: directory)
        }
        await #expect(throws: RuntimeFailure.assetMismatch) {
            _ = try await CoreAIArcticSelectorFactory(directory: directory).load(descriptor: descriptor)
        }
    }

    @Test func invalidArcticVocabularyIsAssetMismatch() async throws {
        let directory = try RuntimeAssetFixtures.memberPackage()
        defer { try? FileManager.default.removeItem(at: directory) }
        _ = try ArcticMemberManifest(directory: directory)
        try Data("ordinary\n".utf8).write(to: directory.appendingPathComponent("vocab.txt"))
        let descriptor = try RuntimeAssetFixtures.descriptor(directory, member: true)
        await #expect(throws: RuntimeFailure.assetMismatch) {
            _ = try await CoreAIArcticSelectorFactory(directory: directory).load(descriptor: descriptor)
        }
    }

    @Test func invalidArcticTemplateDirectoryMissingIsAssetMismatch() async throws {
        let directory = try RuntimeAssetFixtures.standalonePackage()
        defer { try? FileManager.default.removeItem(at: directory) }
        let descriptor = try RuntimeAssetFixtures.descriptor(directory, member: false)
        try FileManager.default.removeItem(at: directory.appendingPathComponent("templates"))
        #expect(throws: RuntimeFailure.assetMismatch) {
            try descriptor.validateAssetCoverage(roots: [directory.appendingPathComponent("selector.aimodel"),
                directory.appendingPathComponent("vocab.txt"), directory.appendingPathComponent("selector_manifest.json"),
                directory.appendingPathComponent("templates")])
        }
        await #expect(throws: RuntimeFailure.assetMismatch) {
            _ = try await CoreAIArcticSelectorFactory(directory: directory).load(descriptor: descriptor)
        }
    }

    @Test func invalidArcticTemplateDirectoryNotADirectoryIsAssetMismatch() async throws {
        let directory = try RuntimeAssetFixtures.standalonePackage()
        defer { try? FileManager.default.removeItem(at: directory) }
        let descriptor = try RuntimeAssetFixtures.descriptor(directory, member: false)
        try FileManager.default.removeItem(at: directory.appendingPathComponent("templates"))
        try Data("not a directory".utf8).write(to: directory.appendingPathComponent("templates"))
        #expect(throws: RuntimeFailure.assetMismatch) {
            try descriptor.validateAssetCoverage(roots: [directory.appendingPathComponent("selector.aimodel"),
                directory.appendingPathComponent("vocab.txt"), directory.appendingPathComponent("selector_manifest.json"),
                directory.appendingPathComponent("templates")])
        }
        await #expect(throws: RuntimeFailure.assetMismatch) {
            _ = try await CoreAIArcticSelectorFactory(directory: directory).load(descriptor: descriptor)
        }
    }

    @Test(arguments: [["vocab.txt", "tokenizer.json"], ["tokenizer.json"]])
    func arcticMemberTokenizerFileIsAssetMismatch(files: [String]) async throws {
        let directory = try RuntimeAssetFixtures.memberPackage()
        defer { try? FileManager.default.removeItem(at: directory) }
        try FileManager.default.removeItem(at: directory.appendingPathComponent("vocab.txt"))
        let contents = ["vocab.txt": "[PAD]\n[UNK]\n[CLS]\n[SEP]\n",
                        "tokenizer.json": #"{"version":"1.0","added_tokens":[],"normalizer":{"type":"BertNormalizer"},"pre_tokenizer":{"type":"BertPreTokenizer"},"model":{"type":"WordPiece","unk_token":"[UNK]","max_input_chars_per_word":100,"vocab":{"[PAD]":0,"[UNK]":1,"[CLS]":2,"[SEP]":3}}}"#]
        for name in files { try Data(try #require(contents[name]).utf8).write(to: directory.appendingPathComponent(name)) }
        let descriptor = try RuntimeAssetFixtures.descriptor(directory, member: true)
        await #expect(throws: RuntimeFailure.assetMismatch) {
            _ = try await CoreAIArcticSelectorFactory(directory: directory).load(descriptor: descriptor)
        }
    }

    @Test(arguments: [RuntimeFailure.unsupportedPackage, .assetMismatch, .unavailableBackend, .resourceDenied, .cancelled,
                      .deadlineExceeded, .inferenceFailed, .requestLimitExceeded, .malformedOutput, .reservedMarker])
    func anArcticLoadErrorPassesThroughUnchanged(failure: RuntimeFailure) async throws {
        let directory = try RuntimeAssetFixtures.memberPackage()
        defer { try? FileManager.default.removeItem(at: directory) }
        let descriptor = try RuntimeAssetFixtures.descriptor(directory, member: true)
        let calls = Mutex(0)
        await #expect(throws: failure) {
            try await CoreAIModelLoad.$modelStandIn.withValue({ _, _, _ in
                calls.withLock { $0 += 1 }
                throw failure
            }) {
                _ = try await CoreAIArcticSelectorFactory(directory: directory).load(descriptor: descriptor)
            }
        }
        #expect(calls.withLock { $0 } == 1)
    }
}
#endif
