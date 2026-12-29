// RerankDirectiveTests.swift
//
// The rerank directive round-trips with the shared key names.
//
// Failure mode: a serialised key that disagrees with the shared key names.

import Testing
import Foundation
@testable import CorpusKit

@Suite("RerankDirective")
struct RerankDirectiveTests {

    @Test("apply and bypass name the qualified profile")
    func factories() {
        #expect(RerankDirective.apply() == RerankDirective(action: .apply, profileID: "ms-marco-minilm-l6-cross-v1"))
        #expect(RerankDirective.bypass(reason: "lab") == RerankDirective(action: .bypass, profileID: "ms-marco-minilm-l6-cross-v1", reason: "lab"))
    }

    @Test("a directive serialises with the shared keys and round-trips")
    func roundTrip() throws {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys]
        let data = try encoder.encode(RerankDirective.apply(reason: "explicit"))
        let json = String(decoding: data, as: UTF8.self)
        #expect(json == "{\"action\":\"apply\",\"profile_id\":\"ms-marco-minilm-l6-cross-v1\",\"reason\":\"explicit\"}")
        let back = try JSONDecoder().decode(RerankDirective.self, from: data)
        #expect(back == RerankDirective.apply(reason: "explicit"))
        // A reason-less directive decodes with the reason key absent.
        let rust = Data("{\"action\":\"bypass\",\"profile_id\":\"ms-marco-minilm-l6-cross-v1\"}".utf8)
        #expect(try JSONDecoder().decode(RerankDirective.self, from: rust) == RerankDirective.bypass())
        let strict = try encoder.encode(RerankDirective.strictTranscript())
        #expect(String(decoding: strict, as: UTF8.self).contains("\"requirement\":\"strict_transcript\""))
        #expect(try JSONDecoder().decode(RerankDirective.self, from: strict) == .strictTranscript())
    }
}
