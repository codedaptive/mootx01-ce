// ManagerLaneStep.swift
//
// The steps of one manager-lane status (S-572 item 1): the exchange's start and
// finish, and the ping. A check names the step that failed, because the same
// code means different things at different steps: before `finish` verifies the
// server signature, the listener has not proved itself.

/// One request of a lane status.
enum ManagerLaneStep: Equatable, Sendable {
    /// `/manager/auth/start`: the exchange's first message. No proof is sent.
    case start
    /// `/manager/auth/finish`: the client proof, answered with the server signature.
    case finish
    /// The ping, with a session token from a verified exchange.
    case ping
}
