import CorpusKit

/// Classifies span-encoder errors for the encoder lane.
enum SpanEncoderLaneFault {
    /// True exactly for `EncoderError.deadlineExceeded` and
    /// `EncoderError.modelDead`, decided by the case, never the text.
    static func isLaneFatal(_ error: any Error) -> Bool {
        switch error as? EncoderError {
        case .deadlineExceeded?, .modelDead?: true
        default: false
        }
    }
}
