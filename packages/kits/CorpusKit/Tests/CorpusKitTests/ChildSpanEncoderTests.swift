// codechi:test zut
#if os(macOS)
import Foundation
import Testing
import CorpusKit
import CorpusKitProviders
import ModelRuntimeKit

@Test(arguments: ["query", "spans", "empty"])
func childSpanEncoderSendsEncode(_ kind: String) async throws {
    let channel = FakeChildEncodeChannel([.success(childResponse(vectors: [[1, 2, 3], [4, 5, 6]]))])
    let queryChannel = FakeChildEncodeChannel([.success(childResponse(vectors: [[1, 2, 3]]))])
    let selected = kind == "query" ? queryChannel : channel
    let encoder = ChildSpanEncoder(spec: childEncoderSpec, modelDirectory: childEncoderDirectory,
                                   computeUnit: .gpu, channel: selected)
    #expect(encoder.spec == childEncoderSpec)
    #expect(encoder.modelDirectory == childEncoderDirectory)
    #expect(encoder.computeUnit == ComputePlacement.Unit.gpu)
    if kind == "query" {
        #expect(try await encoder.encodeQuery("what?") == [1, 2, 3])
    } else if kind == "spans" {
        #expect(try await encoder.encodeSpans(["first", "second"]) == [[1, 2, 3], [4, 5, 6]])
    } else {
        #expect(try await encoder.encodeSpans([]) == [])
    }
    let events = await selected.events
    if kind == "empty" {
        #expect(events.isEmpty)
    } else {
        let payload = MootAIProtocol.EncodeRequest(model: "m", textKind: kind == "query" ? .query : .span,
                                                   texts: kind == "query" ? ["what?"] : ["first", "second"])
        let request = MootAIProtocol.Request(protocolVersion: 6, requestID: 7, encode: payload)
        #expect(events == [.hostSpan(childEncoderDirectory), .exchange("m", .gpu, nil, 0, false, request)])
    }
}

@Test(arguments: childVectorShapes)
func childSpanEncoderChecksAnswerShape(_ vectors: [[Float]]?, _ expected: String) async {
    let channel = FakeChildEncodeChannel([.success(childResponse(vectors: vectors))])
    let encoder = ChildSpanEncoder(spec: childEncoderSpec, modelDirectory: childEncoderDirectory,
                                   computeUnit: .cpu, channel: channel)
    do {
        _ = try await encoder.encodeQuery("query")
        Issue.record("Expected inferenceFailed")
    } catch EncoderError.inferenceFailed(let reason) {
        #expect(reason == expected)
    } catch {
        Issue.record("Unexpected error: \(error)")
    }
}

@Test(arguments: childFailureCases)
func childEncoderMapsChildFailures(_ failure: any Error, _ kind: String, _ message: String) async {
    let channel = FakeChildEncodeChannel([.failure(failure)])
    let encoder = ChildSpanEncoder(spec: childEncoderSpec, modelDirectory: childEncoderDirectory,
                                   computeUnit: .cpu, channel: channel)
    do {
        _ = try await encoder.encodeQuery("query")
        Issue.record("Expected failure")
    } catch EncoderError.engineRefused(let reason) {
        #expect(kind == "refused")
        #expect(reason == message)
    } catch EncoderError.modelUnavailable(let reason) {
        #expect(kind == "unavailable")
        #expect(reason == message)
    } catch EncoderError.inferenceFailed(let reason) {
        #expect(kind == "inference")
        #expect(reason == message)
    } catch is CancellationError {
        #expect(kind == "cancelled")
    } catch {
        Issue.record("Unexpected error: \(error)")
    }
}

@Test(arguments: childPlacementCases, ["encode", "score"])
func childEncoderPlacementFollowsLoadState(_ row: ([ModelLoadStatus]?, ComputePlacement?), _ kind: String) async throws {
    let channel = FakeChildEncodeChannel([
        .success(childResponse(vectors: [[1, 2, 3]], scores: [1], status: row.0)),
        .failure(MootAIFailure.timedOut("killed"))
    ])
    let encoder = ChildSpanEncoder(spec: childEncoderSpec, modelDirectory: childEncoderDirectory, computeUnit: .cpu, channel: channel)
    let scorer = ChildPairScorer(profile: childScorerProfile, modelDirectory: childEncoderDirectory, computeUnit: .cpu, channel: channel)
    if kind == "encode" {
        #expect(await encoder.computePlacement() == nil)
        _ = try await encoder.encodeQuery("q")
        #expect(await encoder.computePlacement() == row.1)
        do { _ = try await encoder.encodeQuery("q"); Issue.record("Expected failure") }
        catch EncoderError.inferenceFailed {}
        #expect(await encoder.computePlacement() == nil)
    } else {
        #expect(await scorer.computePlacement() == nil)
        _ = try await scorer.score(query: "q", spans: ["p"])
        #expect(await scorer.computePlacement() == row.1)
        do { _ = try await scorer.score(query: "q", spans: ["p"]); Issue.record("Expected failure") }
        catch EncoderError.inferenceFailed {}
        #expect(await scorer.computePlacement() == nil)
    }
}

@Test
func childSpanEncoderReattemptDoesNothing() async throws {
    let status = ModelLoadStatus(model: "m", state: .runningLower, unit: .cpu, reason: "refused")
    let channel = FakeChildEncodeChannel([.success(childResponse(vectors: [[1, 2, 3]], status: [status]))])
    let encoder = ChildSpanEncoder(spec: childEncoderSpec, modelDirectory: childEncoderDirectory, computeUnit: .gpu, channel: channel)
    _ = try await encoder.encodeQuery("q")
    let before = await channel.events
    await encoder.reattemptEngine()
    #expect(await channel.events == before)
    #expect(await encoder.computePlacement() == .fallback(.cpu, reason: "refused"))
}
#endif
