// CoreAITwoAssetNamesTests.swift
//
// The two-asset export's file names, and locating both in a model
// directory: a missing asset, or only the retired single asset, is
// modelUnavailable.

import Testing
import Foundation
@testable import CorpusKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

@Suite("CoreAITwoAssetNames", .scratchDirectory)
struct CoreAITwoAssetNamesTests {

    @Test("the cross encoder's two asset names")
    func names() {
        let names = CoreAITwoAssetNames(artifactName: "MsMarcoMinilmL6CrossV1")
        #expect(names.embed == "MsMarcoMinilmL6CrossV1-embed.aimodel")
        #expect(names.encode == "MsMarcoMinilmL6CrossV1-encode.aimodel")
        #expect(CoreAITwoAssetNames.embedFunctionPrefix == "embed_")
        #expect(CoreAITwoAssetNames.encodeFunctionPrefix == "encode_")
    }

    @Test("locate finds both assets, and names the one missing")
    func locate() throws {
        let names = CoreAITwoAssetNames(artifactName: "MsMarcoMinilmL6CrossV1")
        // (asset directories present, the missing name the error must carry; nil = found)
        let table: [(present: [String], missing: String?)] = [
            (["MsMarcoMinilmL6CrossV1-embed.aimodel", "MsMarcoMinilmL6CrossV1-encode.aimodel"], nil),
            (["MsMarcoMinilmL6CrossV1-embed.aimodel"], "MsMarcoMinilmL6CrossV1-encode.aimodel"),
            (["MsMarcoMinilmL6CrossV1.aimodel"], "MsMarcoMinilmL6CrossV1-embed.aimodel"),
        ]
        for row in table {
            let dir = TestScratch.directory.appendingPathComponent("two-asset-\(UUID().uuidString)", isDirectory: true)
            for asset in row.present {
                try FileManager.default.createDirectory(
                    at: dir.appendingPathComponent(asset, isDirectory: true), withIntermediateDirectories: true)
            }
            guard let missing = row.missing else {
                let found = try names.locate(in: dir)
                #expect(found.embed.lastPathComponent == "MsMarcoMinilmL6CrossV1-embed.aimodel")
                #expect(found.encode.lastPathComponent == "MsMarcoMinilmL6CrossV1-encode.aimodel")
                #expect(found.embed.deletingLastPathComponent().path == dir.path)
                continue
            }
            let error = #expect(throws: EncoderError.self, "present: \(row.present)") { try names.locate(in: dir) }
            guard case .modelUnavailable(let message) = error else {
                Issue.record("expected modelUnavailable, got \(String(describing: error))"); continue
            }
            #expect(message.contains(missing), "\(message)")
        }
    }
}
