import Foundation
import Testing
import CorpusKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

@Suite("SpanAssetForm", .scratchDirectory)
struct SpanAssetFormTests {
    @Test("spanArtifactName maps the span model ids to their asset base names", arguments: [
        ("arctic-embed-s-w60", "ArcticEmbedS"),
        ("minilm-l6-v2-w60", "MiniLM-L6-v2"),
        ("some-other-model", "some-other-model"),
    ])
    func artifactName(modelID: String, expected: String) {
        #expect(spanArtifactName(for: modelID) == expected)
    }

    @Test("locate takes the two-asset form when complete, else the one asset, else modelUnavailable", arguments: [
        (["ArcticEmbedS-embed.aimodel", "ArcticEmbedS-encode.aimodel"], "two"),
        (["ArcticEmbedS.aimodel"], "one"),
        (["ArcticEmbedS-embed.aimodel", "ArcticEmbedS-encode.aimodel", "ArcticEmbedS.aimodel"], "two"),
        (["ArcticEmbedS-embed.aimodel"], "unavailable"),
        (["ArcticEmbedS-embed.aimodel", "ArcticEmbedS.aimodel"], "one"),
        ([], "unavailable"),
    ])
    func locate(assets: [String], form: String) throws {
        let dir = TestScratch.directory.appendingPathComponent("span-asset-form-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        for asset in assets {
            try FileManager.default.createDirectory(
                at: dir.appendingPathComponent(asset, isDirectory: true), withIntermediateDirectories: true)
        }
        let embed = dir.appendingPathComponent("ArcticEmbedS-embed.aimodel", isDirectory: true)
        let encode = dir.appendingPathComponent("ArcticEmbedS-encode.aimodel", isDirectory: true)
        let one = dir.appendingPathComponent("ArcticEmbedS.aimodel", isDirectory: true)
        switch form {
        case "two":
            #expect(try SpanAssetForm.locate(in: dir, artifactName: "ArcticEmbedS") == .twoAsset(embed: embed, encode: encode))
        case "one":
            #expect(try SpanAssetForm.locate(in: dir, artifactName: "ArcticEmbedS") == .oneAsset(one))
        default:
            let error = #expect(throws: EncoderError.self) {
                try SpanAssetForm.locate(in: dir, artifactName: "ArcticEmbedS")
            }
            guard case .modelUnavailable(let message)? = error else {
                Issue.record("expected modelUnavailable, got \(String(describing: error))")
                return
            }
            #expect(message.contains(dir.path) && message.contains("ArcticEmbedS"))
        }
    }
}
