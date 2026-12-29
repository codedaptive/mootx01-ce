// ManagerLaneKeepAlivePolicy.swift
//
// The keep-alive's limits (S-555 item 5, S-572 item 1; MOOT_MGR_SPEC §14,
// §17.1): which step follows each check (automatic or a user's lane verb) and each
// lane outcome.

/// The step that follows one check or lane outcome.
enum ManagerLaneKeepAlivePolicy {
    /// The check cadence: MOOT_MGR_SPEC §17 feature 1, "every 5 s".
    static let intervalSeconds = 5

    /// The step after a check, automatic or a user's lane verb. A `finish` that failed before the server
    /// signature checked stops, whatever its code (a 429, a malformed 200, a
    /// refusal): that listener has not proved itself and has had its one proof
    /// (S-555 item 5, S-572 item 1, MOOT_MGR_SPEC §17.1). Anything else follows
    /// the outcome's rule.
    static func next(after check: ManagerLaneCheck) -> ManagerLaneKeepAliveStep {
        if check.failedStep == .finish && !check.serverVerified { return .stop }
        return next(after: check.outcome)
    }

    /// The step after a lane outcome, and the rule for a check that is not an
    /// unverified `finish` failure:
    /// - `daemon_not_verified` stops: a listener that failed to prove itself gets
    ///   at most one proof (§17.1), so only the user's next verb sends another.
    /// - `throttled` and `busy` wait the daemon's `retryAfterSeconds` (§14), and
    ///   never less than the interval.
    /// - Everything else waits the interval. With no credential the check sends
    ///   nothing, and a daemon that is down is checked again, so the page shows it
    ///   coming back.
    static func next(after outcome: ManagerLaneOutcome) -> ManagerLaneKeepAliveStep {
        switch outcome {
        case .failed(.daemonNotVerified):
            .stop
        case let .failed(.throttled(seconds)), let .failed(.busy(seconds)):
            .wait(seconds: max(intervalSeconds, seconds ?? intervalSeconds))
        default:
            .wait(seconds: intervalSeconds)
        }
    }
}
