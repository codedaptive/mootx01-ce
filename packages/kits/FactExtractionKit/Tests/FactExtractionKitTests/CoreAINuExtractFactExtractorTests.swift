import FactExtractionKit
import Foundation
import ModelRuntimeKit
import Testing
@testable import FactExtractionKitProviders

@Test("continuation preserves Unicode scalar and UTF-8 offsets")
func factContinuationUnicodeOffsets() throws {
    let source = "é😀\nJack's birthday"
    let first = try #require(FactSourceChunker.next(originalSource: source,
        start: 0, startUTF8Byte: 0, maximumCharacters: 6))
    #expect(first.text == "é😀\n" && first.span.end == 3 && first.span.endUTF8Byte == 7)
    let next = try #require(FactSourceChunker.next(originalSource: source,
        start: 3, startUTF8Byte: 7, maximumCharacters: 50))
    #expect(next.text == "Jack's birthday" && next.span.endUTF8Byte == source.utf8.count)
    #expect(FactSourceChunker.next(originalSource: source, start: 1,
        startUTF8Byte: 1, maximumCharacters: 6) == nil)
}

@Test("NuExtract codec preserves source input and passes partial facts through empty for the validator")
func nuExtractCodecContract() throws {
    let source = "Jack's birthday is June 20th."
    let spec = FactExtractorModelSpec(
        providerID: "apple-coreai-nuextract",
        modelID: "numind/NuExtract-1.5-tiny",
        modelVersion: "q8", schemaVersion: "kgfact-extraction-v1",
        extractorKind: .specializedModel,
        maximumInputCharacters: 12_000, maximumFactsPerSource: 16)
    let request = FactExtractionRequest(
        sourceID: "drawer-1", sourceDigest: "digest", sourceText: source,
        eligibleSourceSpans: [FactSourceSpan(
            start: 0, end: source.unicodeScalars.count,
            startUTF8Byte: 0, endUTF8Byte: source.utf8.count)],
        maximumFacts: 4)

    #expect(NuExtractFactCodec.prompt(for: request).contains(source))
    let response = try NuExtractFactCodec.response(
        from: "prefix {\"facts\":[{\"subject\":\"Jack\",\"predicate\":\"birthday\",\"object\":\"June 20th\",\"evidence\":\"jack's birthday is june 20th.\"}]} trailing",
        request: request, spec: spec)
    #expect(response.providerID == spec.providerID)
    #expect(response.candidates.count == 1)
    #expect(response.candidates[0].object == "June 20th")
    #expect(response.candidates[0].evidenceQuote == source)
    #expect(response.candidates[0].confidence == 0.8)
    #expect(response.candidates[0].assertionKind == .asserted)

    // A partial fact is not an error: it passes through with empty fields so
    // the grounding validator rejects it (emptyField) and counts it, and the
    // other candidates in the same response survive.
    let partial = try NuExtractFactCodec.response(
        from: "{\"facts\":[{\"subject\":\"Jack\"}]}",
        request: request, spec: spec)
    #expect(partial.candidates.count == 1)
    #expect(partial.candidates[0].predicate.isEmpty)
    #expect(FactGroundingValidator.validate(
        response: partial, request: request, originalSource: source,
        expectedSpec: spec).accepted.isEmpty)

    // Unusable output is not evidence that the source contains no facts.
    #expect(throws: FactExtractionError.self) {
        try NuExtractFactCodec.response(
            from: "{\"facts\":[{\"subject\":\"Ja", request: request, spec: spec)
    }
    #expect(try NuExtractFactCodec.response(
        from: "{\"facts\":[]}", request: request, spec: spec).candidates.isEmpty)
}

/// The Tiny frames on the pipe keep worker protocol 6's keys: the extraction
/// request's own keys inside `extraction`, and a shaped prompt with its whole
/// budget, the golden frame (Rust twin: `the_tiny_answers_cross_as_these_bytes`
/// in `tiny_payload`).
@Test("the Tiny request frames keep protocol 6's keys")
func tinyFramesKeepTheirKeys() throws {
    let source = "Jack's birthday is June 20th."
    let request = FactExtractionRequest(sourceID: "drawer-1", sourceDigest: "digest", sourceText: source,
        eligibleSourceSpans: [FactSourceSpan(start: 0, end: source.unicodeScalars.count,
                                             startUTF8Byte: 0, endUTF8Byte: source.utf8.count)],
        maximumFacts: 4)
    let extraction = MootAIProtocol.Request(protocolVersion: MootAIProtocol.version, requestID: 17,
                                            extraction: try MootAIPayload(encoding: request))
    let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(extraction)) as? [String: Any])
    let sent = try #require(object["extraction"] as? [String: Any])
    let spans = try #require(sent["eligibleSourceSpans"] as? [[String: Any]])
    #expect(object["requestId"] as? Int == 17 && object["protocolVersion"] as? Int == 6)
    #expect(sent["sourceId"] as? String == "drawer-1" && spans.first?["startUtf8Byte"] as? Int == 0)
    let shaped = MootAIProtocol.Request(protocolVersion: 6, requestID: 3, shapedPrompt: try MootAIPayload(encoding:
        ShapedPrompt(prompt: "p", maximumInputTokens: 6144, maximumChunks: 2, maximumFacts: 4,
                     deadlineUnixMilliseconds: 1_790_000_000_000)))
    let golden = #"{"protocolVersion":6,"requestId":3,"shapedPrompt":{"prompt":"p","maximumInputTokens":6144,"maximumChunks":2,"maximumFacts":4,"deadlineUnixMilliseconds":1790000000000}}"#
    #expect(try JSONSerialization.jsonObject(with: JSONEncoder().encode(shaped)) as? NSDictionary
            == JSONSerialization.jsonObject(with: Data(golden.utf8)) as? NSDictionary)
}

/// The Tiny client's error for each failure of the mootai child
/// (FACTEXTRACTIONKIT_SPEC § The Tiny extractor over the child): a start that
/// fails or is refused, and an answer coded `waiting` or `modelOff`, leave the
/// work queued as `unavailable`; an unknown or absent code is `inferenceFailed`.
@Test("each mootai child failure reaches the Tiny client as the error the spec names", arguments: [
    (MootAIFailure.previousChildNotExited(processID: 42, waitedSeconds: 0.3),
     FactExtractionError.unavailable("mootai: the previous child 42 has not exited 0.3 s after its kill")),
    (.unavailable("start mootai: no such file"), .unavailable("start mootai: no such file")),
    (.inferenceFailed("died twice"), .inferenceFailed("died twice")),
    (.malformedResponse("out of protocol"), .malformedResponse("out of protocol")),
    (.timedOut("mootai request deadline exceeded"), .timedOut("mootai request deadline exceeded")),
    (.answered(code: "waiting", message: "refused"), .unavailable("refused")),
    (.answered(code: "modelOff", message: "off"), .unavailable("off")),
    (.answered(code: "invalidRequest", message: "bound"), .invalidRequest("bound")),
    (.answered(code: "needsSubdivision", message: "long"), .needsSubdivision("long")),
    (.answered(code: nil, message: "broke"), .inferenceFailed("broke")),
])
func mootAIFailureMapsToTheTinyError(_ row: (MootAIFailure, FactExtractionError)) {
    #expect(FactExtractionError(mootAI: row.0) == row.1)
}

/// The stop rule on the shared cases: the first complete
/// object, without what follows it; braces inside strings and escaped quotes
/// are not counted. Rust twin: `the_generation_ends_at_its_first_complete_json_object`.
@Test("the generation ends at its first complete JSON object")
func generationEndsAtItsFirstCompleteJSONObject() {
    #expect(NuExtractFactCodec.firstJSONObject(in: "{\n    \"age\": []\n}\n") == "{\n    \"age\": []\n}")
    #expect(NuExtractFactCodec.firstJSONObject(in: #"lead {"a": "}\"{"} trailing {"b": 1}"#) == #"{"a": "}\"{"}"#)
    #expect(NuExtractFactCodec.firstJSONObject(in: #"{"a": {"b": []}}}"#) == #"{"a": {"b": []}}"#)
    #expect(NuExtractFactCodec.firstJSONObject(in: #"{"a": ["#) == nil)
    #expect(NuExtractFactCodec.firstJSONObject(in: "no object") == nil)
    // A quote followed by a combining mark is still a quote: the scan is over Unicode scalars.
    #expect(NuExtractFactCodec.firstJSONObject(in: "{\"a\": \"\u{0301}}\"} tail") == "{\"a\": \"\u{0301}}\"}")
}

@Test("the NuExtract engine actor serialises requests through one engine call and names itself in the spec")
func inlineHostSeam() async throws {
    let base = FactExtractorModelSpec(
        providerID: "apple-coreai-nuextract-worker",
        modelID: "numind/NuExtract-1.5-tiny",
        modelVersion: "q8", schemaVersion: "kgfact-extraction-v1",
        extractorKind: .specializedModel,
        maximumInputCharacters: 12_000, maximumFactsPerSource: 16)
    let spec = CoreAINuExtractInlineFactExtractor.inlineSpec(base)
    #expect(spec.providerID == "apple-coreai-nuextract-inline")
    #expect(spec.modelID == base.modelID && spec.maximumFactsPerSource == 16)
    let counter = ActorCounter()
    let host = CoreAINuExtractInlineFactExtractor(spec: spec) { request in
        await counter.bump()
        return FactExtractionResponse(
            sourceDigest: request.sourceDigest, providerID: spec.providerID,
            modelID: spec.modelID, modelVersion: spec.modelVersion,
            schemaVersion: spec.schemaVersion, candidates: [])
    }
    let request = FactExtractionRequest(
        sourceID: "s", sourceDigest: "d", sourceText: "Jack's birthday is June 20th.",
        eligibleSourceSpans: [], maximumFacts: 4)
    let response = try await host.extract(request)
    #expect(response.providerID == "apple-coreai-nuextract-inline")
    #expect(await counter.value == 1)
}

private actor ActorCounter {
    var value = 0
    func bump() { value += 1 }
}

@Test("bounded continuation preserves words on long lines")
func factContinuationWordBoundary() throws {
    let source = "assistant: A shorter name is sexual compulsions. Other alternatives follow."
    let first = try #require(FactSourceChunker.next(originalSource: source,
        start: 0, startUTF8Byte: 0, maximumCharacters: 39))
    #expect(first.text == "assistant: A shorter name is sexual ")
    let next = try #require(FactSourceChunker.next(originalSource: source,
        start: first.span.end, startUTF8Byte: first.span.endUTF8Byte, maximumCharacters: 100))
    #expect(first.text + next.text == source)
    #expect(next.text.hasPrefix("compulsions."))
}
