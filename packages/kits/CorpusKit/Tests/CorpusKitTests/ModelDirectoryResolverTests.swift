// Tests for ModelDirectoryResolver.
//
// Four discriminating tests:
//
//  1. resolverFindsFixtureBundle — resolver finds the test fixture directory
//     via the test bundle and passes vocab.txt sha256 verification.
//     Failure mode: a stale model loads silently (wrong directory returned
//     despite mismatched vocab).
//
//  2. corruptedVocabReturnsNil — a vocab.txt with wrong content returns nil
//     and does not hand back a URL for the corrupted directory.
//     Failure mode: a tampered or stale vocab silently passes verification.
//
//  3. unknownModelIDReturnsNil — an unrecognised model ID returns nil
//     without crashing.
//     Failure mode: resolver crashes or returns a non-existent URL.
//
//  4. crossEncoderSlotNeedsBothAssets — the cross encoder's slot passes only
//     with both its embed and encode assets beside a matching vocab.txt.
//     Failure mode: a slot missing one asset, or holding only the retired
//     single asset, resolves and then fails to load.
//
// The test bundle fixture at Tests/Fixtures/encoder-models/minilm-l6-v2-w60/
// contains the real vocab.txt (231 KB, sha256-pinned) and a placeholder
// MiniLM-L6-v2.aimodel directory. The real Core AI asset is not
// committed; the .aimodel placeholder lets the resolver confirm directory
// presence without the full binary artifact.

import Testing
import Foundation
import CorpusKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

@Suite("ModelDirectoryResolver", .scratchDirectory)
struct ModelDirectoryResolverTests {

    // MARK: - Helpers

    /// A temporary configuration directory that holds no model (the
    /// configured slot stays empty throughout these tests).
    private func emptyDataDirectory() throws -> URL {
        let tmp = TestScratch.directory
            .appendingPathComponent("moot-resolver-tests-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
        return tmp
    }

    // MARK: - Tests

    /// Resolver finds the fixture directory in the test bundle and passes
    /// vocab.txt sha256 verification.
    ///
    /// Failure mode: a stale model loads silently — the resolver would return
    /// a URL to a directory whose vocab.txt has the wrong sha256.
    @Test func resolverFindsFixtureBundle() throws {
        let dataDir = try emptyDataDirectory()
        defer { try? FileManager.default.removeItem(at: dataDir) }

        // The test bundle's resource path contains the fixture directory at:
        // Fixtures/encoder-models/minilm-l6-v2-w60/
        // It is declared via .copy("../Fixtures") in the test target's
        // resources block.
        let bundle = Bundle.module

        let result = ModelDirectoryResolver.encoderModelDirectory(
            for: "minilm-l6-v2-w60",
            dataDirectory: dataDir,
            bundle: bundle
        )

        #expect(result != nil, "resolver must return a URL for the test fixture bundle")
        if let url = result {
            let vocabPath = url.appendingPathComponent("vocab.txt")
            #expect(FileManager.default.fileExists(atPath: vocabPath.path),
                    "returned URL must point to a directory containing vocab.txt")
        }
    }

    /// A corrupted vocab.txt (wrong bytes) causes the resolver to return nil
    /// instead of handing back the directory with bad vocab content.
    ///
    /// Failure mode: resolver returns a URL despite sha256 mismatch,
    /// causing the encoder to tokenise with a wrong vocabulary.
    @Test func corruptedVocabReturnsNil() throws {
        // Build a data directory whose configured slot has a corrupted vocab.txt.
        // The resolver looks in dataDirectory/models/<modelID>/ (slot 1).
        let dataDir = TestScratch.directory
            .appendingPathComponent("moot-corrupt-\(UUID().uuidString)", isDirectory: true)
        // Construct the full slot-1 model directory path.
        let modelDir = dataDir
            .appendingPathComponent("models", isDirectory: true)
            .appendingPathComponent("minilm-l6-v2-w60", isDirectory: true)
        let aimodelDir = modelDir.appendingPathComponent("MiniLM-L6-v2.aimodel", isDirectory: true)
        try FileManager.default.createDirectory(at: aimodelDir, withIntermediateDirectories: true)
        // Write corrupted vocab — any bytes that differ from the real sha256.
        let badVocab = Data("not-a-real-vocab".utf8)
        try badVocab.write(to: modelDir.appendingPathComponent("vocab.txt"))

        defer { try? FileManager.default.removeItem(at: dataDir) }

        // Pass Bundle.main as the bundle: it does not contain a minilm-l6-v2-w60
        // directory during swift test runs, so the resolver tries slot 1 only
        // and must reject it due to the bad sha256.
        let result = ModelDirectoryResolver.encoderModelDirectory(
            for: "minilm-l6-v2-w60",
            dataDirectory: dataDir,
            bundle: Bundle.main
        )

        #expect(result == nil,
                "resolver must return nil when vocab.txt sha256 does not match")
    }

    /// An unknown model ID returns nil without crashing.
    ///
    /// Failure mode: resolver crashes or returns a URL to a non-existent
    /// directory when handed an unrecognised model identifier.
    @Test func unknownModelIDReturnsNil() throws {
        let dataDir = try emptyDataDirectory()
        defer { try? FileManager.default.removeItem(at: dataDir) }

        let result = ModelDirectoryResolver.encoderModelDirectory(
            for: "nonexistent-model-v99",
            dataDirectory: dataDir,
            bundle: Bundle.module
        )

        #expect(result == nil,
                "resolver must return nil for an unrecognised model ID")
    }

    /// The cross encoder's slot passes only with both Core AI assets, embed
    /// and encode, beside a vocab.txt of the profile's hash; the retired
    /// single asset does not satisfy it.
    @Test func crossEncoderSlotNeedsBothAssets() throws {
        // The fixture vocabulary is the same uncased BERT vocab the profile pins.
        let vocab = try #require(Bundle.module.url(
            forResource: "vocab", withExtension: "txt", subdirectory: "minilm-l6-v2-w60"))
        let table: [(assets: [String], passes: Bool)] = [
            (["MsMarcoMinilmL6CrossV1-embed.aimodel", "MsMarcoMinilmL6CrossV1-encode.aimodel"], true),
            (["MsMarcoMinilmL6CrossV1-embed.aimodel"], false),
            (["MsMarcoMinilmL6CrossV1-encode.aimodel"], false),
            (["MsMarcoMinilmL6CrossV1.aimodel"], false),
        ]
        for row in table {
            let dir = try emptyDataDirectory()
            defer { try? FileManager.default.removeItem(at: dir) }
            try FileManager.default.copyItem(at: vocab, to: dir.appendingPathComponent("vocab.txt"))
            for asset in row.assets {
                try FileManager.default.createDirectory(
                    at: dir.appendingPathComponent(asset, isDirectory: true), withIntermediateDirectories: true)
            }
            let result = ModelDirectoryResolver.verified(
                directory: dir, modelID: CrossEncoderProfile.minilmL6.modelID, source: "test")
            #expect(result == (row.passes ? dir : nil), "assets: \(row.assets)")
        }
    }

    @Test func arcticSpanSlotTakesEitherCompleteForm() throws {
        let vocab = try #require(Bundle.module.url(
            forResource: "vocab", withExtension: "txt", subdirectory: "minilm-l6-v2-w60"))
        let table: [(assets: [String], passes: Bool)] = [
            (["ArcticEmbedS-embed.aimodel", "ArcticEmbedS-encode.aimodel"], true),
            (["ArcticEmbedS.aimodel"], true),
            (["ArcticEmbedS-embed.aimodel"], false),
            ([], false),
        ]
        for row in table {
            let dir = try emptyDataDirectory()
            defer { try? FileManager.default.removeItem(at: dir) }
            try FileManager.default.copyItem(at: vocab, to: dir.appendingPathComponent("vocab.txt"))
            for asset in row.assets {
                try FileManager.default.createDirectory(
                    at: dir.appendingPathComponent(asset, isDirectory: true), withIntermediateDirectories: true)
            }
            let result = ModelDirectoryResolver.verified(
                directory: dir, modelID: EncoderModelSeed.modelID, source: "test")
            #expect(result == (row.passes ? dir : nil), "assets: \(row.assets)")
        }
    }
}
