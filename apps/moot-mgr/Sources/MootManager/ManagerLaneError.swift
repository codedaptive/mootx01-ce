// ManagerLaneError.swift
//
// Why a manager-lane action failed (S-527), and the code moot-mgr's control
// routes report for it.

/// Why a lane action failed. No case carries the password, the setup code, key
/// bytes or a token.
enum ManagerLaneError: Error, Equatable, Sendable {
    case laneNotRunning
    case unreachable
    case passwordTooShort
    case passwordNotSet
    case passwordWrong
    case setupRefused
    case throttled(retryAfterSeconds: Int?)
    case busy(retryAfterSeconds: Int?)
    case unavailable
    case refused(status: Int, code: String?)
    case badResponse
    case weakVerifier
    case daemonNotVerified
    case credentialStale

    /// The code moot-mgr's control routes report.
    var code: String {
        switch self {
        case .laneNotRunning: "lane_not_running"
        case .unreachable: "lane_unreachable"
        case .passwordTooShort: "password_too_short"
        case .passwordNotSet: "password_not_set"
        case .passwordWrong: "unauthorized"
        case .setupRefused: "setup_refused"
        case .throttled: "throttled"
        case .busy: "busy"
        case .unavailable: "unavailable"
        case let .refused(_, code): code ?? "refused"
        case .badResponse: "bad_response"
        case .weakVerifier: "weak_verifier"
        case .daemonNotVerified: "daemon_not_verified"
        case .credentialStale: "credential_stale"
        }
    }

    /// A wrong password, no stored verifier, or a verifier the held keys were not
    /// derived for drops the whole credential and the session token held with it;
    /// in `status`, only while the held credential is still the one that status
    /// used and the port epoch has not moved. Every other failure keeps the keys, so a later status in the same run
    /// reuses them.
    var dropsCredential: Bool {
        switch self {
        case .passwordWrong, .passwordNotSet, .credentialStale: true
        default: false
        }
    }
}
