import Foundation
import Testing
@testable import ModelRuntimeKit

struct PayloadExample: Codable, Equatable {
    let text: String
    let deadline: Int64
    let confidence: Double
    let optional: String?
    let nested: [[Int]]
}

private struct ExtractionExample: Codable, Equatable {
    let sourceDigest: String
    let sourceText: String
    let maximumFacts: Int
    let deadlineUnixMilliseconds: Int64
}

private struct ResultExample: Codable, Equatable {
    struct Candidate: Codable, Equatable { let subject: String; let confidence: Double }
    let sourceDigest: String
    let candidates: [Candidate]
}

private struct PromptExample: Codable, Equatable {
    let prompt: String
    let maximumInputTokens: Int
    let maximumChunks: Int
    let maximumFacts: Int
}

@Suite("Opaque mootai payload")
struct MootAIPayloadTests {
    @Test(arguments: [
        PayloadExample(text: "notes", deadline: 1_790_000_000_000, confidence: 0.8, optional: nil, nested: [[1, 2], [], [3]]),
        PayloadExample(text: "", deadline: -1, confidence: -0.25, optional: "present", nested: [[], [0]])
    ])
    func payloadRoundTrip(value: PayloadExample) throws {
        let payload = try MootAIPayload(encoding: value)
        #expect(try payload.decode(PayloadExample.self) == value)
        if value.optional == nil {
            let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(payload)) as? [String: Any])
            #expect(object["optional"] == nil)
        }
    }

    @Test(arguments: [
        ("extraction", #"{"protocolVersion":6,"requestId":31,"extraction":{"sourceDigest":"d1","sourceText":"Ada wrote the notes","maximumFacts":4,"deadlineUnixMilliseconds":1790000000000}}"#),
        ("result", #"{"protocolVersion":6,"requestId":31,"result":{"sourceDigest":"d1","candidates":[{"subject":"Ada","confidence":0.8}]}}"#),
        ("shapedPrompt", #"{"protocolVersion":6,"requestId":32,"shapedPrompt":{"prompt":"p","maximumInputTokens":2048,"maximumChunks":1,"maximumFacts":3}}"#)
    ])
    func envelopePreservesJSON(kind: String, frame: String) throws {
        let original = Data(frame.utf8)
        let encoded: Data
        if kind == "result" {
            let response = try JSONDecoder().decode(MootAIProtocol.Response.self, from: original)
            #expect(try response.result?.decode(ResultExample.self) == ResultExample(sourceDigest: "d1",
                candidates: [.init(subject: "Ada", confidence: 0.8)]))
            encoded = try JSONEncoder().encode(response)
        } else {
            let request = try JSONDecoder().decode(MootAIProtocol.Request.self, from: original)
            if kind == "extraction" {
                #expect(try request.extraction?.decode(ExtractionExample.self) == ExtractionExample(sourceDigest: "d1",
                    sourceText: "Ada wrote the notes", maximumFacts: 4, deadlineUnixMilliseconds: 1_790_000_000_000))
            } else {
                #expect(try request.shapedPrompt?.decode(PromptExample.self) == PromptExample(prompt: "p",
                    maximumInputTokens: 2048, maximumChunks: 1, maximumFacts: 3))
            }
            encoded = try JSONEncoder().encode(request)
        }
        let before = try #require(JSONSerialization.jsonObject(with: original) as? NSDictionary)
        let after = try #require(JSONSerialization.jsonObject(with: encoded) as? NSDictionary)
        #expect(before == after)
    }
}
