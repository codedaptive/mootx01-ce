// ManagerLaneCallError.swift
//
// Why a manager-lane JSON-RPC call failed, and the code moot-mgr's routes report
// for it.

/// Why a `ManagerLaneClient.call` failed. No case carries a token, the password,
/// or the text of a JSON-RPC error message.
enum ManagerLaneCallError: Error, Equatable, Sendable {
    /// No credential is held: the user must connect with the password first.
    case needsPassword
    /// The daemon answered 403 `not_in_scope`: the method is outside the lane's scope.
    case notInScope
    /// The reply was over `ManagerLaneReplyCap.callLimit`.
    case replyTooLarge
    /// The lane failed before or instead of the method's answer.
    case lane(ManagerLaneError)
    /// The method answered with a JSON-RPC error; only its code is kept.
    case rpcError(code: Int)

    /// The code moot-mgr's routes report.
    var code: String {
        switch self {
        case .needsPassword: "needs_password"
        case .notInScope: "not_in_scope"
        case .replyTooLarge: "reply_too_large"
        case .rpcError: "rpc_error"
        case let .lane(error): error.code
        }
    }

    /// The Retry-After seconds of a throttled or busy lane; nil otherwise.
    var retryAfterSeconds: Int? {
        switch self {
        case let .lane(.throttled(seconds)), let .lane(.busy(seconds)): seconds
        default: nil
        }
    }
}
