#if os(macOS)
import Foundation

/// Stops the parent chooses (a restart, a recycle, an idle exit, nothing left
/// to host), the pending reap of a child that outlives its reap deadline, and
/// the actor's waits for a change.
extension MootAIModelChild {
    /// End the child on purpose (a restart, a recycle, an idle exit, nothing left to host).
    /// The stop holds the actor for the graceful exit and then the reap of the
    /// kill, each bounded by the child's graceful-exit period; a child unreaped
    /// at that deadline is recorded as pending (`recordPendingReap`) instead of
    /// being waited for, and a start refuses until it is reaped.
    func stopChild() {
        guard let stopping = child else { return }
        let reaped = stopping.stop(graceful: true)
        child = nil
        if reaped {
            // Detached only after the stop returns: while it waits for the child to
            // exit the child is alive, and a memory sample still reports its bytes.
            memory.detach()
        } else {
            // Still resident, so the memory probe keeps naming it: a sample reads the
            // stopping child or none, never a stale or a newer child.
            recordPendingReap(stopping, serial: launches)
        }
        childPackages = []
        wake()
    }

    /// Record `stopped`, killed and still unreaped at its reap deadline, as the
    /// pending child, and reap it in the background. The poll runs in a detached
    /// task that sleeps between observations, never in the actor, so no call is
    /// held; when the child is seen to exit the actor clears the pending record
    /// (`reapFinished`). Nothing cancels the task, so the loop ends only on the exit.
    /// The poll is not the only way the record clears: it needs a thread of the
    /// cooperative pool, which blocking work can hold for seconds after the child
    /// is reaped, so a start looks at the child itself (`confirmPendingReap`).
    func recordPendingReap(_ stopped: MootAIProcess, serial: UInt64) {
        pendingReap = PendingReap(serial: serial, processID: stopped.process.processIdentifier,
                                  waitedSeconds: stopped.reapDeadlineSeconds, stopped: stopped)
        Task.detached { [weak self] in
            while !stopped.hasExited { try? await Task.sleep(for: .milliseconds(20)) }
            await self?.reapFinished(serial: serial)
        }
    }

    /// Clear the pending child when its reap observation already sees it exited:
    /// one look, no wait, the same observation the background reap polls. A
    /// child still running stays pending, so a start still refuses while the
    /// previous child is unreaped.
    func confirmPendingReap() {
        guard let pendingReap, pendingReap.stopped.hasExited else { return }
        reapFinished(serial: pendingReap.serial)
    }

    /// Child `serial` was seen to exit, by the background reap or by
    /// `confirmPendingReap`: it is no longer
    /// counted, a start may launch again, and the memory probe stops naming it
    /// (only when the pending record is still this child's: a start cannot have
    /// launched another while it was pending, but the check keeps a stale reap
    /// from detaching a later child's identity).
    func reapFinished(serial: UInt64) {
        guard pendingReap?.serial == serial else { return }
        pendingReap = nil
        memory.detach()
        wake()
    }

    func scheduleIdleReap() {
        let generation = useGeneration
        Task { [idleSeconds = limits.idleSeconds] in
            try? await Task.sleep(for: .milliseconds(Int(idleSeconds * 1000)))
            self.reapIfIdle(since: generation)
        }
    }

    func reapIfIdle(since generation: UInt64) {
        guard useGeneration == generation, inFlight.isEmpty, child != nil else { return }
        stopChild()
        gpuFirst = []
        startUnit = requestedUnit
    }

    func waitForChange() async {
        await withCheckedContinuation { waiters.append($0) }
    }

    func wake() {
        let woken = waiters
        waiters = []
        for waiter in woken { waiter.resume() }
    }
}
#endif
