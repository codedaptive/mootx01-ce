import Foundation
import FactExtractionKit

/// Why a Jev request did not produce a verdict. No case carries the key or
/// the request; the descriptions are fixed texts. Rust twin: `JevJudgeFailure`.
public enum JevJudgeFailure: Error, Equatable, Sendable, CustomStringConvertible {
    /// No network path to the service.
    case offline
    /// A read or write took longer than the timeout.
    case timeout
    /// HTTP 429.
    case rateLimited
    /// A 3xx answer: redirects are refused.
    case redirect
    /// The body passed the size cap (`JevRequest.maximumResponseBytes`).
    case oversized
    /// The body is not an answer with `answers.stated.noul` in [0, 1].
    case malformed
    /// Any other HTTP status.
    case status(Int)
    /// Any other transport failure; its fixed label.
    case transport(String)

    public var description: String {
        switch self {
        case .offline: return "jev judge: offline"
        case .timeout: return "jev judge: timed out"
        case .rateLimited: return "jev judge: rate limited"
        case .redirect: return "jev judge: redirect refused"
        case .oversized: return "jev judge: response over the size cap"
        case .malformed: return "jev judge: malformed answer"
        case .status(let code): return "jev judge: HTTP \(code)"
        case .transport(let label): return "jev judge: transport failure (\(label))"
        }
    }
}
