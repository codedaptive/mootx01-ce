// CrossEncoderProfileTests.swift
//
// The packaged cross-encoder profile carries the lab's values and
// round-trips column-style.
//
// Failure mode: a serialised key that disagrees with the shared key names.

import Testing
import Foundation
@testable import CorpusKit

@Suite("CrossEncoderProfile")
struct CrossEncoderProfileTests {

    @Test("the qualified profile carries the lab's values")
    func qualifiedProfile() {
        let p = CrossEncoderProfile.minilmL6
        #expect(p.modelID == "ms-marco-minilm-l6-cross-v1")
        #expect(p.modelVersion == "233902d25c440f23af6f7d6e94d2946bac0bee0a")
        #expect(p.tokenizerHash == EncoderModelSpec.floor.tokenizerHash)
        #expect(p.maxSequence == 512)
        #expect(p.pool == 50)
        #expect(p.head == 30)
        #expect(p.spans == 3)
        #expect(p.rrfK == 60)
    }

    @Test("artifactName is the Pascal-cased model id (same string as the Rust twin)")
    func artifactName() {
        #expect(CrossEncoderProfile.minilmL6.artifactName == "MsMarcoMinilmL6CrossV1")
    }

    @Test("model_version matches both cross-encoder manifests")
    func modelVersionMatchesManifests() throws {
        let here = URL(fileURLWithPath: #filePath)
        let repoRoot = here
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
        let manifestDir = repoRoot.appendingPathComponent("tools/encoder-models", isDirectory: true)
        for name in ["cross-encoder-models-onnx.json", "cross-encoder-models-apple.json"] {
            let url = manifestDir.appendingPathComponent(name)
            let data = try Data(contentsOf: url)
            let json = try JSONSerialization.jsonObject(with: data) as? [String: Any]
            let version = json?["model_version"] as? String
            #expect(
                version == CrossEncoderProfile.minilmL6.modelVersion,
                "\(name): model_version '\(version ?? "nil")' != profile '\(CrossEncoderProfile.minilmL6.modelVersion)'"
            )
        }
    }

    @Test("a profile serialises with column-style keys and round-trips")
    func roundTrip() throws {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys]
        let data = try encoder.encode(CrossEncoderProfile.minilmL6)
        let json = String(decoding: data, as: UTF8.self)
        #expect(json.contains("\"model_id\":\"ms-marco-minilm-l6-cross-v1\""))
        #expect(json.contains("\"rrf_k\":60"))
        #expect(json.contains("\"max_sequence\":512"))
        #expect(json.contains("\"tokenizer_hash\":"))
        let back = try JSONDecoder().decode(CrossEncoderProfile.self, from: data)
        #expect(back == CrossEncoderProfile.minilmL6)
    }
}
