import Foundation

/// A failure of the mootai child, as `MootAIChild` throws it to its caller
/// (MODELRUNTIMEKIT_SPEC § The mootai child, Failures and Answers). A
/// `RuntimeFailure` an answer names is thrown as that `RuntimeFailure`, not as
/// this type. Each kit's client maps these cases to its own error. Rust twin:
/// `model_runtime_kit::mootai_child::MootAIFailure`.
///
/// `MootAIChild` throws `previousChildNotExited` from a start (`readyChild`)
/// while a killed child has not been reaped by its reap deadline; it never
/// waits in that case. `MootAIBackend` turns that case into
/// `RuntimeFailure.unavailableBackend`, so the work stays queued.
public enum MootAIFailure: Error, Sendable, Equatable, CustomStringConvertible {
    /// The previous child `processID` was killed, and had not exited
    /// `waitedSeconds` after its kill when that reap deadline passed. The
    /// start that threw this launched no child.
    case previousChildNotExited(processID: Int32, waitedSeconds: TimeInterval)
    /// The child cannot start: its executable is unavailable, or its process
    /// does not start ("start <name>: ...").
    case unavailable(String)
    case inferenceFailed(String)
    /// The child answered out of protocol ("mootai answered out of protocol:
    /// <reason>"), or answered without the payload its request asks for.
    case malformedResponse(String)
    /// A request outlived its watchdog ("mootai request deadline exceeded").
    case timedOut(String)
    /// The child's own error answer: its wire code (`waiting`, `modelOff`,
    /// `unavailable`, ...; nil when it gave none) and its text.
    case answered(code: String?, message: String)

    /// The failure's text. `previousChildNotExited` prints what the Rust port's
    /// `Display` prints, with `waitedSeconds` to one decimal place; every other
    /// case prints its message.
    public var description: String {
        switch self {
        case .previousChildNotExited(let processID, let waitedSeconds):
            "mootai: the previous child \(processID) has not exited \(String(format: "%.1f", waitedSeconds)) s after its kill"
        case .unavailable(let message), .inferenceFailed(let message), .malformedResponse(let message),
             .timedOut(let message), .answered(_, let message):
            message
        }
    }
}
