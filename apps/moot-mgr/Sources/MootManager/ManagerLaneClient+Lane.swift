// ManagerLaneClient+Lane.swift
//
// One lane lock per client: every verb and every call, the automatic check included, holds it
// from its first request to its last, so no two requests of different verbs or calls ever interleave.
// A stop latch keeps the automatic check silent after any unverified finish
// failure until a user verb starts after that failure (§17.1).
//
// The lock's and the latch's stored state stays in ManagerLaneClient.swift: an
// extension cannot hold stored properties.

extension ManagerLaneClient {
    /// A lane verb's unlocked body, chosen inside the actor.
    enum Verb {
        case setUp(code: String, password: String)
        case connect(password: String)
        case status
    }

    /// One user verb under the lane lock. A user verb that started after the
    /// latched failure clears the latch before its body runs.
    func userVerb(_ verb: Verb, reached: (ManagerLaneStep) -> Void) async -> ManagerLaneOutcome {
        let begun = await enterLane()
        defer { leaveLane() }
        if let latch = stopLatch, begun > latch.event { stopLatch = nil }
        return await runVerb(verb, reached: reached).outcome
    }

    /// Run a verb's body, holding the lock, and judge its check: an unverified
    /// finish failure (the stop rule of `ManagerLaneKeepAlivePolicy`) sets the
    /// stop latch at a new lane event, holding that check.
    func runVerb(_ verb: Verb, reached: (ManagerLaneStep) -> Void) async -> ManagerLaneCheck {
        var last: ManagerLaneStep?
        let tracked: (ManagerLaneStep) -> Void = { step in
            last = step
            reached(step)
        }
        let outcome: ManagerLaneOutcome
        switch verb {
        case let .setUp(code, password): outcome = await setUpBody(code: code, password: password, reached: tracked)
        case let .connect(password): outcome = await connectBody(password: password, reached: tracked)
        case .status: outcome = await statusBody(reached: tracked)
        }
        let check = ManagerLaneCheck(outcome, lastStep: last)
        if check.failedStep == .finish && !check.serverVerified { stopLatch = (nextLaneEvent(), check) }
        return check
    }

    /// Number this verb's start, tell the seam, and take the lane lock, queueing
    /// in the same actor turn as the seam call. Returns the verb's start event.
    func enterLane() async -> Int {
        let begun = nextLaneEvent()
        laneVerbBegun()
        if laneHeld {
            await withCheckedContinuation { laneWaiters.append($0) }
        } else {
            laneHeld = true
        }
        return begun
    }

    /// Hand the lane lock to the first waiter, or free it when none waits.
    func leaveLane() {
        guard !laneWaiters.isEmpty else {
            laneHeld = false
            return
        }
        laneWaiters.removeFirst().resume()
    }

    func nextLaneEvent() -> Int {
        laneEvents += 1
        return laneEvents
    }
}
