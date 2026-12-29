// ManagerLaneClient+Check.swift
//
// The user's lane verbs as checks (S-572 item 1, S-573): each reports the last
// step it reached, so the keep-alive policy can tell a failure before the daemon
// proved itself from one after. Each is one user verb under the lane lock, so it
// clears a stop latch set before it began. The automatic check is `check()`.

extension ManagerLaneClient {
    /// One `status()`, with the step it failed at: the user's status verb.
    /// `status` reports `.ping` only with a token from a verified exchange in
    /// hand, so a check that reached the ping is server-verified.
    func statusCheck() async -> ManagerLaneCheck {
        var last: ManagerLaneStep?
        let outcome = await status { last = $0 }
        return ManagerLaneCheck(outcome, lastStep: last)
    }

    /// One `setUp(code:password:)`, with the lane step it failed at; the setup
    /// request itself is not a lane step.
    func setUpCheck(code: String, password: String) async -> ManagerLaneCheck {
        var last: ManagerLaneStep?
        let outcome = await setUp(code: code, password: password) { last = $0 }
        return ManagerLaneCheck(outcome, lastStep: last)
    }

    /// One `connect(password:)`, with the step it failed at.
    func connectCheck(password: String) async -> ManagerLaneCheck {
        var last: ManagerLaneStep?
        let outcome = await connect(password: password) { last = $0 }
        return ManagerLaneCheck(outcome, lastStep: last)
    }
}
