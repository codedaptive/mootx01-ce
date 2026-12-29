#if os(macOS)
import Foundation
import Synchronization
import Testing
@testable import ModelRuntimeKit

/// A stop whose reap is held: a start is refused at once and launches
/// nothing, and the actor is released within the stop's budget.
@Suite("MootAIChild held reap", .processQuiet(.shared))
struct MootAIChildReapTests: MootAIChildFixtures {

/// G1 (S-196): a start during a held reap is refused at once with the previous
/// child's pid and the reap deadline it waited. Under S-196 `unload` returns once
/// the bounded reap has given up, so the start runs after the deadline, during the
/// held reap.
@Test("a start during a held reap is refused with the previous child's pid and its reap deadline")
func aStartDuringAHeldReapIsRefusedWithThePreviousChildPID() async throws {
    let timing = ChildPhaseTiming()
    defer { timing.report("aStartDuringAHeldReapIsRefusedWithThePreviousChildPID") }
    try await withHeldReap(timing: timing) { held in
        let p = try descriptor("p")
        timing.mark("unload-call")
        let stopBegan = ContinuousClock.now
        await held.model.unload(packageID: "p")
        timing.mark("unload-return")
        var refusal: Error?
        timing.mark("refused-backend-call")
        do { _ = try await held.child.backend(descriptor: p, judgeTemplateSHA256: nil) } catch { refusal = error }
        timing.mark("refused-backend-return")
        #expect((refusal as? MootAIFailure) == MootAIFailure.previousChildNotExited(processID: held.pid, waitedSeconds: 0.3),
                "the start was not refused with previousChildNotExited: \(String(describing: refusal))")
        // graceful (0.3 s) + reap deadline (0.3 s) + 1 s margin
        #expect(stopBegan.duration(to: ContinuousClock.now) < .seconds(1.6),
                "the refusal came after the stop's budget plus its margin")
    }
}

/// G2 (S-196): a start refused during a held reap launches no child.
@Test("a start refused during a held reap launches no child")
func aStartRefusedDuringAHeldReapLaunchesNoChild() async throws {
    let timing = ChildPhaseTiming()
    defer { timing.report("aStartRefusedDuringAHeldReapLaunchesNoChild") }
    try await withHeldReap(timing: timing) { held in
        let p = try descriptor("p")
        timing.mark("unload-call")
        await held.model.unload(packageID: "p")
        timing.mark("unload-return")
        let launchesBefore = await held.child.childLaunches()
        var refused = false
        timing.mark("refused-backend-call")
        do { _ = try await held.child.backend(descriptor: p, judgeTemplateSHA256: nil) } catch { refused = true }
        timing.mark("refused-backend-return")
        #expect(refused, "the start during the held reap was not refused")
        #expect(await held.child.childLaunches() == launchesBefore, "the start during the held reap launched a child")
    }
}

/// G3 (S-196, Swift only): queue an actor call while stop is inside its reap,
/// then require its completion before releasing the held reap. The observation
/// rendezvous proves ordering; an independent dispatch timer bounds cleanup even
/// if the actor's reap wait never checks its deadline.
@Test("an actor call during a held reap returns within the graceful period, the reap deadline and a margin")
func anActorCallDuringAHeldReapReturnsWithinTheBudget() async throws {
    try await withHeldReap { held in
        let reapEntered = Mutex(false)
        let stopReturned = Mutex(false)
        let emergencyReleased = Mutex(false)
        let call = Mutex<(issued: ContinuousClock.Instant?, returned: ContinuousClock.Instant?, duringStop: Bool)>((nil, nil, false))
        let leaveObservation = DispatchSemaphore(value: 0)
        held.hold.onNextObservation {
            reapEntered.withLock { $0 = true }
            // This rendezvous holds stop inside the observation until the other
            // task has issued health(). It does not release the reap hold.
            _ = leaveObservation.wait(timeout: .now() + 8)
        }
        let emergency = DispatchWorkItem {
            emergencyReleased.withLock { $0 = true }
            held.hold.release()
            leaveObservation.signal()
        }
        // Independent of both tasks and the child actor: even an unbounded reap
        // cannot prevent the hold and its rendezvous from being released.
        DispatchQueue.global().asyncAfter(deadline: .now() + 8, execute: emergency)
        defer {
            held.hold.release()
            leaveObservation.signal()
            emergency.cancel()
        }

        let entryDeadline = ContinuousClock.now.advanced(by: .seconds(2))
        let stop = Task.detached {
            await held.model.unload(packageID: "p")
            stopReturned.withLock { $0 = true }
        }
        while !reapEntered.withLock({ $0 }) && ContinuousClock.now < entryDeadline {
            try? await Task.sleep(for: .milliseconds(1))
        }
        let entered = reapEntered.withLock { $0 }
        #expect(entered, "stop never entered its reap observation")
        guard entered else {
            held.hold.release()
            leaveObservation.signal()
            await stop.value
            return
        }

        let health = Task.detached {
            // Recorded immediately before the actor hop, while stop is parked
            // in the reap observation rather than after unload has returned.
            let duringStop = !stopReturned.withLock { $0 }
            call.withLock {
                $0.issued = ContinuousClock.now
                $0.duringStop = duringStop
            }
            leaveObservation.signal()
            _ = await held.child.health()
            call.withLock { $0.returned = ContinuousClock.now }
        }
        // Task dispatch is a setup precondition, not part of health's budget.
        // The task itself opens the rendezvous immediately after recording its
        // issue, so a delayed test continuation cannot prolong that rendezvous.
        let issueDeadline = ContinuousClock.now.advanced(by: .seconds(2))
        while call.withLock({ $0.issued == nil }) && ContinuousClock.now < issueDeadline {
            try? await Task.sleep(for: .milliseconds(1))
        }
        let issued = call.withLock { $0 }
        #expect(issued.issued != nil, "health() was not issued while stop was in reap")
        #expect(issued.duringStop, "stop returned before the concurrent health() call was issued")
        // Graceful period (0.3 s) + reap deadline (0.3 s) + 1 s margin,
        // measured from the actual concurrent actor-call issue.
        let deadline = (issued.issued ?? ContinuousClock.now).advanced(by: .seconds(1.6))
        while call.withLock({ $0.returned == nil }) && ContinuousClock.now < deadline {
            try? await Task.sleep(for: .milliseconds(5))
        }
        let observed = call.withLock { $0 }
        let returnedInTime = observed.returned.map { $0 <= deadline } ?? false
        #expect(returnedInTime,
                "health() queued during the held reap did not return within the 1.6 s stop budget; issued: \(String(describing: observed.issued)), returned: \(String(describing: observed.returned))")
        #expect(!emergencyReleased.withLock { $0 }, "the emergency release opened the reap hold before the timing assertion")
        // Only after the timing assertion may the reap finish. Join both tasks
        // after releasing it, so the unbounded-wait mutant also cleans up.
        held.hold.release()
        await health.value
        await stop.value
    }
}
}
#endif
