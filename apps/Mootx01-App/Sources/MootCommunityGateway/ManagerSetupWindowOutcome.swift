/// The result of asking the daemon to open the manager setup window.
///
/// Descriptions name the case (and an RPC error's code) and never contain the setup code.
public enum ManagerSetupWindowOutcome: Sendable, Equatable, CustomStringConvertible,
    CustomDebugStringConvertible {
    /// The window opened; the code is shown to the user.
    case opened(ManagerSetupWindowCode)
    /// The daemon answered but did not open the window.
    case refused(ManagerSetupWindowRefusal)
    /// The daemon could not be reached or could not complete the request.
    case daemonUnavailable(ManagerSetupWindowUnavailability)

    /// The case name, with the RPC error code for a refusal; never the setup code.
    public var description: String {
        switch self {
        case .opened: return "opened"
        case .refused(.rpcError(let code)): return "refused(rpcError \(code))"
        case .refused(.malformedResult): return "refused(malformedResult)"
        case .daemonUnavailable(.noConnection): return "daemonUnavailable(noConnection)"
        case .daemonUnavailable(.unanswered): return "daemonUnavailable(unanswered)"
        case .daemonUnavailable(.internalError): return "daemonUnavailable(internalError)"
        }
    }

    /// The same text as `description`.
    public var debugDescription: String { description }
}
