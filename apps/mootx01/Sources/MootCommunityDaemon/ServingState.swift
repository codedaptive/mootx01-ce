// ServingState.swift
// The LAN coordinator's internal serving state machine.

import Foundation

// MARK: - Internal serving state

/// Internal state machine for the coordinator.
///
/// This is separate from the public `LANStatus` enum so internal state carries
/// the credential, the accept thread and its stop controls without exposing them
/// in the public API. It holds no listening fd: the accept thread alone uses and
/// closes the listener.
enum ServingState {
    case stopped
    case active(
        port: UInt16,
        credential: LANCredential,
        thread: Thread,
        stopFlag: LANAcceptStopFlag,
        loopExit: LANAcceptLoopExit,
        wakePipe: LANWakePipe
    )
    case interrupted(reason: String)
    case failed(reason: String)

    /// Public representation.
    func asLANStatus(bindAddress: String) -> LANStatus {
        switch self {
        case .stopped:
            return .stopped
        case let .active(port, credential, _, _, _, _):
            let auth = credential.isValid(at: Date()) ? LANAuthentication.valid : .expired
            let endpoint = "http://\(bindAddress):\(port)"
            return .active(endpoint: endpoint, authentication: auth)
        case let .interrupted(reason):
            return .interrupted(reason: reason)
        case let .failed(reason):
            return .failed(reason: reason)
        }
    }
}
