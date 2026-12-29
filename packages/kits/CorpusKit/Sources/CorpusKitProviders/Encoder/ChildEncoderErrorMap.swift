#if os(macOS)
import CorpusKit
import ModelRuntimeKit

enum ChildEncoderErrorMap {
    static func encoderError(_ error: any Error, model: String) -> any Error {
        switch error {
        case is CancellationError:
            error
        case let failure as MootAIFailure:
            mapped(failure, model: model)
        case let failure as RuntimeFailure where failure == .unavailableBackend:
            EncoderError.modelUnavailable("\(model): the breaker of the model's mootai child is open")
        default:
            EncoderError.inferenceFailed(String(describing: error))
        }
    }

    private static func mapped(_ failure: MootAIFailure, model: String) -> EncoderError {
        switch failure {
        case .answered(code: "waiting"?, let message):
            .engineRefused(message)
        case .answered(code: "modelOff"?, let message), .answered(code: "unavailable"?, let message),
             .unavailable(let message):
            .modelUnavailable("\(model): \(message)")
        case .previousChildNotExited:
            .modelUnavailable("\(model): \(failure.description)")
        case .answered(_, let message), .inferenceFailed(let message), .malformedResponse(let message),
             .timedOut(let message):
            .inferenceFailed(message)
        }
    }
}
#endif
