// ManagerLaneKeepAlive.swift
//
// moot-mgr's automatic manager-lane check (S-555; MOOT_MGR_SPEC §17 feature 1).
// It runs in moot-mgr's server, not the page, so the page holds no control
// token between checks. Each check is the lane client's `check()`: a ping with
// the held session token from a verified exchange, and a new exchange only when
// there is none or the daemon answers `token_invalid` (S-573); any other failed ping
// clears the token, so the next check exchanges (S-577). The policy reads
// the step a check failed at, so a listener that has not proved itself gets one
// proof. The user's lane verbs feed their checks in through `record`, which
// replaces the cached status and re-arms the loop from that check by the same
// policy, so a user verb's unverified `finish` failure stops it too. After any
// unverified `finish` failure, automatic or user, the client's `check()` sends
// nothing and, while a credential is held, returns that failure until a user verb
// starts after it, so a loop a user verb re-armed meanwhile stops at its next check.

import Foundation

/// The keep-alive loop and its cached status. At most one loop schedules checks;
/// a cancelled loop finishes its in-flight check and ends.
actor ManagerLaneKeepAlive {
    private let check: @Sendable () async -> ManagerLaneCheck
    private let sleep: @Sendable (Int) async throws -> Void
    private let clock: @Sendable () -> Date

    private var status = ManagerLaneKeepAliveStatus(outcome: nil, checkedAt: nil, automatic: true)
    /// Bumped by each `record`, so a check that was in flight when the user's verb
    /// answered does not overwrite the newer outcome.
    private var generation = 0
    private var started = false
    private var stopped = false
    private var task: Task<Void, Never>?
    /// How many loop tasks `start` and `record` have launched: lets a test prove a
    /// launch did not happen without waiting on the scheduler.
    private(set) var loopLaunches = 0

    /// - Parameters:
    ///   - check: One lane check (production: the lane client's `check()`).
    ///   - sleep: Waits the given seconds; throws when the wait is cancelled.
    ///   - clock: Stamps each outcome.
    init(
        check: @escaping @Sendable () async -> ManagerLaneCheck,
        sleep: @escaping @Sendable (Int) async throws -> Void = { try await Task.sleep(for: .seconds($0)) },
        clock: @escaping @Sendable () -> Date = { Date() }
    ) {
        self.check = check
        self.sleep = sleep
        self.clock = clock
    }

    /// The cached status: what `GET /api/lane` serves.
    func latest() -> ManagerLaneKeepAliveStatus { status }

    /// One check. Its outcome becomes the cached status unless a `record` came in
    /// while the check was in flight; the policy's step is returned either way.
    func tick() async -> ManagerLaneKeepAliveStep {
        let snapshot = generation
        let result = await check()
        let step = ManagerLaneKeepAlivePolicy.next(after: result)
        if generation == snapshot {
            status = ManagerLaneKeepAliveStatus(outcome: result.outcome, checkedAt: clock(), automatic: step != .stop)
        }
        return step
    }

    /// The loop: an optional first wait, then check and wait by the policy until
    /// it says stop, a wait throws, or the task is cancelled.
    func run(firstWait: Int?) async {
        if let firstWait {
            do { try await sleep(firstWait) } catch { return }
        }
        while !Task.isCancelled {
            guard case let .wait(seconds) = await tick(), !Task.isCancelled else { return }
            do { try await sleep(seconds) } catch { return }
        }
    }

    /// Start the loop; the first check runs at once. Calling it again does nothing.
    func start() {
        guard !started else { return }
        started = true
        loopLaunches += 1
        task = Task { await self.run(firstWait: nil) }
    }

    /// Stop the loop: a later `record` updates the status but starts no loop.
    func stop() {
        stopped = true
        task?.cancel()
        task = nil
    }

    /// The check of the user's own lane verb. Its outcome becomes the cached
    /// status, and a started loop restarts from it by the policy that judges the
    /// automatic check: after a wait when the policy says wait, not at all when it
    /// says stop.
    func record(userCheck check: ManagerLaneCheck) {
        generation += 1
        let step = ManagerLaneKeepAlivePolicy.next(after: check)
        status = ManagerLaneKeepAliveStatus(outcome: check.outcome, checkedAt: clock(), automatic: step != .stop)
        guard started, !stopped else { return }
        task?.cancel()
        task = nil
        if case let .wait(seconds) = step {
            loopLaunches += 1
            task = Task { await self.run(firstWait: seconds) }
        }
    }
}
