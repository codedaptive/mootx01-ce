import Foundation

enum MootAIHostingPart: Sendable, Equatable {
    case worker
    case spanEncoder
    case pairScorer

    init?(serving request: MootAIProtocol.Request) {
        if request.extraction != nil || request.shapedPrompt != nil {
            self = .worker
        } else if request.encode != nil {
            self = .spanEncoder
        } else if request.score != nil {
            self = .pairScorer
        } else {
            return nil
        }
    }

    func of(_ hosting: MootAIHosting) -> MootAIHosting {
        switch self {
        case .worker: MootAIHosting(workerArguments: hosting.workerArguments)
        case .spanEncoder: MootAIHosting(spanEncoder: hosting.spanEncoder)
        case .pairScorer: MootAIHosting(pairScorer: hosting.pairScorer)
        }
    }
}
