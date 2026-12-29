import CorpusKit

public enum SpanEncodeFailureKind: String, Sendable, Equatable {
    case inferenceFailed = "inference failed"
    case loadFailed = "load failed"
    case engineRefused = "engine refused"
    case wrongVectorCount = "wrong vector count"

    public init?(error: any Error) {
        guard let encoderError = error as? EncoderError else {
            self = .inferenceFailed
            return
        }
        switch encoderError {
        case .inferenceFailed: self = .inferenceFailed
        case .loadFailed, .modelUnavailable, .tokenizerMismatch: self = .loadFailed
        case .engineRefused: self = .engineRefused
        case .deadlineExceeded, .modelDead: return nil
        }
    }
}
