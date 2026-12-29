// codechi:test zut
#if os(macOS)
import Foundation
import Testing
import CorpusKit
import CorpusKitProviders
import ModelRuntimeKit

@Test(arguments: [false, true])
func childPairScorerSendsScore(_ empty: Bool) async throws {
    let channel = FakeChildEncodeChannel([.success(childResponse(scores: [0.25, -0.5]))])
    let scorer = ChildPairScorer(profile: childScorerProfile, modelDirectory: childEncoderDirectory,
                                 computeUnit: .gpu, channel: channel)
    #expect(scorer.profile == childScorerProfile)
    #expect(scorer.backend == "mootai")
    if empty {
        #expect(try await scorer.score(query: "q", spans: []) == [])
        #expect(await channel.events.isEmpty)
    } else {
        #expect(try await scorer.score(query: "q", spans: ["first", "second"]) == [0.25, -0.5])
        let payload = MootAIProtocol.ScoreRequest(model: "m", query: "q", passages: ["first", "second"])
        let request = MootAIProtocol.Request(protocolVersion: 6, requestID: 7, score: payload)
        #expect(await channel.events == [.hostPair(childEncoderDirectory), .exchange("m", .gpu, nil, 0, false, request)])
    }
}

@Test(arguments: childScoreShapes)
func childPairScorerChecksAnswerShape(_ scores: [Float]?, _ expected: String) async {
    let channel = FakeChildEncodeChannel([.success(childResponse(scores: scores))])
    let scorer = ChildPairScorer(profile: childScorerProfile, modelDirectory: childEncoderDirectory,
                                 computeUnit: .cpu, channel: channel)
    do {
        _ = try await scorer.score(query: "q", spans: ["passage"])
        Issue.record("Expected inferenceFailed")
    } catch EncoderError.inferenceFailed(let reason) {
        #expect(reason == expected)
    } catch {
        Issue.record("Unexpected error: \(error)")
    }
}
#endif
