// ManagerLaneCheck.swift
//
// The result of one manager-lane check, automatic or a user's lane verb (S-572
// item 1, S-573): the outcome, plus what the keep-alive policy needs to keep a
// listener that has not proved itself to one proof.

/// One check's outcome, the step that failed, and whether the daemon had proved
/// itself.
struct ManagerLaneCheck: Equatable, Sendable {
    let outcome: ManagerLaneOutcome
    /// The step whose request was being sent or answered when the check failed.
    /// Nil on success, and when no lane step was reached (no credential, no port,
    /// a short password, or a failed setup request).
    let failedStep: ManagerLaneStep?
    /// True when the session token the check used came from an exchange whose
    /// server signature checked: when connected, and on any ping.
    let serverVerified: Bool

    init(_ outcome: ManagerLaneOutcome, failedStep: ManagerLaneStep? = nil, serverVerified: Bool = false) {
        self.outcome = outcome
        self.failedStep = failedStep
        self.serverVerified = serverVerified
    }

    /// A check from the last step the client reported before it answered: that
    /// step failed only when the outcome is a failure, and the daemon had proved
    /// itself only when the last step was the ping, which the client reports only
    /// with a verified token in hand.
    init(_ outcome: ManagerLaneOutcome, lastStep: ManagerLaneStep?) {
        guard case .failed = outcome else {
            self.init(outcome, serverVerified: lastStep == .ping)
            return
        }
        self.init(outcome, failedStep: lastStep, serverVerified: lastStep == .ping)
    }
}
