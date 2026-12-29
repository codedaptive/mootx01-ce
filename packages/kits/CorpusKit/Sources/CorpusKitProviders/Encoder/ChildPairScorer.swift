#if os(macOS)
import CorpusKit
import Foundation
import ModelRuntimeKit

public final class ChildPairScorer: PairScorer {
    public let profile: CrossEncoderProfile
    public let modelDirectory: URL
    public let computeUnit: ComputePlacement.Unit
    public let backend = "mootai"
    private let child: ChildModelExchange

    public init(profile: CrossEncoderProfile, modelDirectory: URL, computeUnit: ComputePlacement.Unit,
                channel: any MootAIEncodeChannel) {
        self.profile = profile
        self.modelDirectory = modelDirectory
        self.computeUnit = computeUnit
        child = ChildModelExchange(model: profile.modelID, computeUnit: computeUnit, channel: channel)
    }

    public func score(query: String, spans: [String]) async throws -> [Float] {
        guard !spans.isEmpty else { return [] }
        let model = profile.modelID
        let response = try await child.send(hosting: { [modelDirectory] in
            await $0.hostPairScorer(directory: modelDirectory)
        }) { id in
            MootAIProtocol.Request(protocolVersion: MootAIProtocol.version, requestID: id,
                                   score: MootAIProtocol.ScoreRequest(model: model, query: query, passages: spans))
        }
        guard let scores = response.scoring?.scores else {
            throw EncoderError.inferenceFailed("\(model): mootai answered no scoring")
        }
        guard scores.count == spans.count else {
            throw EncoderError.inferenceFailed(
                "\(model): mootai answered \(scores.count) scores for \(spans.count) passages")
        }
        guard scores.allSatisfy(\.isFinite) else {
            throw EncoderError.inferenceFailed("\(model): mootai answered a non-finite score")
        }
        return scores
    }

    public func computePlacement() async -> ComputePlacement? {
        child.placement()
    }
}
#endif
