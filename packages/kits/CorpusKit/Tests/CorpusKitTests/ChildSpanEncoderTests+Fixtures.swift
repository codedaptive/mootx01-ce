#if os(macOS)
import Foundation
import CorpusKit
import CorpusKitProviders
import ModelRuntimeKit

let childEncoderDirectory = URL(fileURLWithPath: "/models/m")
let childEncoderSpec = EncoderModelSpec(
    modelID: "m", modelVersion: "1", dim: 3, queryPrefix: "query: ", docPrefix: "passage: ",
    pooling: .mean, tokenizerHash: "hash", windowWords: 60, overlapDivisor: 2, maxSpans: 32, maxSequence: 256)
let childScorerProfile = CrossEncoderProfile(
    modelID: "m", modelVersion: "1", tokenizerHash: "hash", maxSequence: 256, pool: 50, head: 30, spans: 3, rrfK: 60)

func childResponse(vectors: [[Float]]? = nil, scores: [Float]? = nil,
                   status: [ModelLoadStatus]? = nil) -> MootAIProtocol.Response {
    var response = MootAIProtocol.Response(protocolVersion: MootAIProtocol.version, requestID: 7,
                                           result: nil, rawOutput: nil, error: nil)
    response.encoding = vectors.map { MootAIProtocol.EncodeOutput(vectors: $0) }
    response.scoring = scores.map { MootAIProtocol.ScoreOutput(scores: $0) }
    response.loadState = status
    return response
}

let childVectorShapes: [([[Float]]?, String)] = [
    (nil, "m: mootai answered no encoding"),
    ([], "m: mootai answered 0 vectors for 1 texts"),
    ([[1, 2]], "m: mootai answered a vector of 2 floats, expected 3"),
    ([[1, 2, 3], [4, 5, 6]], "m: mootai answered 2 vectors for 1 texts")
]
let childScoreShapes: [([Float]?, String)] = [
    (nil, "m: mootai answered no scoring"),
    ([], "m: mootai answered 0 scores for 1 passages"),
    ([1, 2], "m: mootai answered 2 scores for 1 passages"),
    ([.nan], "m: mootai answered a non-finite score"),
    ([.infinity], "m: mootai answered a non-finite score"),
    ([-.infinity], "m: mootai answered a non-finite score")
]
let childFailureCases: [(any Error, String, String)] = [
    (MootAIFailure.answered(code: "waiting", message: "later"), "refused", "later"),
    (MootAIFailure.answered(code: "modelOff", message: "off"), "unavailable", "m: off"),
    (MootAIFailure.answered(code: "unavailable", message: "missing"), "unavailable", "m: missing"),
    (MootAIFailure.unavailable("start"), "unavailable", "m: start"),
    (MootAIFailure.previousChildNotExited(processID: 42, waitedSeconds: 1), "unavailable",
     "m: mootai: the previous child 42 has not exited 1.0 s after its kill"),
    (RuntimeFailure.unavailableBackend, "unavailable", "m: the breaker of the model's mootai child is open"),
    (MootAIFailure.answered(code: "other", message: "bad"), "inference", "bad"),
    (MootAIFailure.answered(code: nil, message: "unknown"), "inference", "unknown"),
    (MootAIFailure.answered(code: "dead", message: "dead model"), "inference", "dead model"),
    (MootAIFailure.inferenceFailed("mootai child died twice on one request: dead model"), "inference", "mootai child died twice on one request: dead model"),
    (MootAIFailure.malformedResponse("malformed"), "inference", "malformed"),
    (MootAIFailure.timedOut("watchdog kill"), "inference", "watchdog kill"),
    (RuntimeFailure.deadlineExceeded, "inference", "deadlineExceeded"),
    (MootAIProtocol.ProtocolError.unexpectedEOF, "inference", "unexpected EOF inside worker frame"),
    (CancellationError(), "cancelled", "")
]
let childPlacementCases: [([ModelLoadStatus]?, ComputePlacement?)] = [
    (nil, nil),
    ([ModelLoadStatus(model: "other", state: .running, unit: .gpu)], nil),
    ([ModelLoadStatus(model: "m", state: .waiting)], nil),
    ([ModelLoadStatus(model: "m", state: .off)], nil),
    ([ModelLoadStatus(model: "m", state: .waiting, unit: .gpu)], nil),
    ([ModelLoadStatus(model: "m", state: .off, unit: .gpu)], nil),
    ([ModelLoadStatus(model: "m", state: .running, unit: .neuralEngine)], .on(.neuralEngine)),
    ([ModelLoadStatus(model: "m", state: .running, unit: .gpu)], .on(.gpu)),
    ([ModelLoadStatus(model: "m", state: .runningLower, unit: .cpu, reason: "refused")], .fallback(.cpu, reason: "refused")),
    ([ModelLoadStatus(model: "m", state: .runningLower, unit: .gpu)], .on(.gpu)),
    ([ModelLoadStatus(model: "other", state: .running, unit: .cpu),
      ModelLoadStatus(model: "m", state: .running, unit: .gpu),
      ModelLoadStatus(model: "m", state: .running, unit: .cpu)], .on(.gpu))
]

enum ChildChannelEvent: Sendable, Equatable {
    case hostSpan(URL)
    case hostPair(URL)
    case exchange(String?, ModelComputeUnit?, String?, TimeInterval, Bool, MootAIProtocol.Request)
}

actor FakeChildEncodeChannel: MootAIEncodeChannel {
    private var answers: [Result<MootAIProtocol.Response, any Error>]
    private(set) var events: [ChildChannelEvent] = []

    init(_ answers: [Result<MootAIProtocol.Response, any Error>]) {
        self.answers = answers
    }

    func hostSpanEncoder(directory: URL) async { events.append(.hostSpan(directory)) }
    func hostPairScorer(directory: URL) async { events.append(.hostPair(directory)) }

    func exchange(model: String?, startUnit: ModelComputeUnit?, packageID: String?, timeoutSeconds: TimeInterval,
                  answersWork: Bool, _ build: @Sendable (UInt64) -> MootAIProtocol.Request) async throws
        -> MootAIProtocol.Response {
        events.append(.exchange(model, startUnit, packageID, timeoutSeconds, answersWork, build(7)))
        return try answers.removeFirst().get()
    }
}
#endif
