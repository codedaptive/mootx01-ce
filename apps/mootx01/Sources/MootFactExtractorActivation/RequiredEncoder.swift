import CorpusKitProviders

public enum RequiredEncoder: Equatable, Sendable {
    case spanEncoder, pairScorer

    public init?(name: String) {
        switch name {
        case CorpusKitHosting.spanEncoderModelID: self = .spanEncoder
        case CorpusKitHosting.pairScorerModelID: self = .pairScorer
        default: return nil
        }
    }
}
