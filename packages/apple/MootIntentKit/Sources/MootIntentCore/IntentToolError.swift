import Foundation

// MARK: - IntentToolError

/// Carries a failed call as a thrown error, so the host shows the reason rather
/// than reporting success. The three cases name the three origins of a failure,
/// and their wording differs: a refusal says the MOOT declined, a transport
/// failure says the MOOT could not be reached, and a not-sent failure says it
/// could not be reached and nothing was sent. The throwing call sites in this
/// core and in the kit above it throw these through `IntentCallResult.throwIfFailed()`.
/// The sites that branch on `isTransportFailure` throw `transportFailed` for a
/// not-sent failure too. `recallDrawers` answers `[]` for every origin;
/// `recallDrawersThrowingTransport` throws only `transportFailed`.
public enum IntentToolError: Error, CustomLocalizedStringResourceConvertible {
    /// The substrate or the ARIA surface declined the operation. The payload is its reply.
    case substrateRefused(String)
    /// No answer arrived, so the outcome is unknown. The payload is the reason the connection gave.
    case transportFailed(String)
    /// The call never left the app, so nothing happened. The payload is the
    /// reason the caller gave for not sending.
    case notSent(String)

    public var localizedStringResource: LocalizedStringResource {
        switch self {
        case .substrateRefused(let why):
            return "The MOOT refused the operation: \(why)"
        case .transportFailed(let why):
            return "The MOOT could not be reached: \(why)"
        case .notSent(let why):
            return "The MOOT could not be reached, so nothing was sent: \(why)"
        }
    }
}
