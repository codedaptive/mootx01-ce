#if os(macOS)
import Foundation

/// Readying a child for the next request, and launching one.
extension MootAIModelChild {
    /// A running child fit for the next request: an ended one is cleared, a
    /// due restart waits for the requests in flight to answer, and a new one
    /// starts when none runs.
    ///
    /// When exactly a start waits for the previous child, and when it fails
    /// (S-191, S-196). A start that finds a child to replace stops it inside
    /// this call: the stop holds the actor synchronously, first for the
    /// graceful exit (at most the graceful-exit period), then, if the child had
    /// to be killed, for the reap of the kill (at most the same period again),
    /// so such a start waits at most graceful + reap deadline, and a child that
    /// exits earlier shortens it. Past the reap deadline with the child still
    /// unreaped the stop gives up waiting and records the child as pending. A
    /// start checks the pending child's observation without waiting and fails if
    /// it still indicates the child is running, so no second child is launched
    /// beside it. Once the background reap or the start's own check
    /// (`confirmPendingReap`) sees it exit, the pending record clears and the
    /// start can launch, subject to the breaker and launch errors.
    ///
    /// - Throws: `RuntimeFailure.unavailableBackend` while the breaker is
    ///   open; `MootAIFailure.previousChildNotExited` while the previous child
    ///   is unreaped past its reap deadline; `MootAIFailure.unavailable` when
    ///   the child cannot start.
    func readyChild() async throws {
        while true {
            if let child, !child.process.isRunning {
                childEnded(serial: launches, reason: "exited between requests", pipeEnded: true)
            }
            if restartDue, child != nil {
                if inFlight.isEmpty { stopChild() } else { await waitForChange(); continue }
            }
            restartDue = false
            if child == nil {
                confirmPendingReap()
                if let pendingReap {
                    throw MootAIFailure.previousChildNotExited(processID: pendingReap.processID,
                                                               waitedSeconds: pendingReap.waitedSeconds)
                }
                try launch()
            }
            return
        }
    }

    /// Start the next child, authenticate its pipe-bound identity, and begin reading its frames.
    /// Throws the breaker's refusal or the process launch error without starting a reader.
    func launch() throws {
        if deathsInARow >= MootAIChild.maximumDeathsInARow, let lastDeath {
            let elapsed = uptime() - lastDeath
            if elapsed >= 0, elapsed < MootAIChild.cooldownSeconds { throw RuntimeFailure.unavailableBackend }
        }
        let process = Process()
        process.executableURL = executableURL
        process.arguments = argumentsPrefix + hosting.arguments(gpuFirst: gpuFirst, startUnit: startUnit)
        let started = try MootAIProcess.launch(process, graceSeconds: gracefulExitSeconds, reapObservation: reapObservation)
        launches += 1
        let serial = launches
        child = started
        // A same-parent replacement can have this pid even while Foundation's
        // running flag is true. Authenticate both pipe peers between matching
        // live-child birth-time reads instead. Retaining the parent ends keeps
        // those launch-specific pipes alive throughout validation; actor isolation
        // prevents a stop from closing them here. A failed read attaches nothing.
        let candidate = candidateProcessID(process.processIdentifier)
        let identity = withExtendedLifetime(started) {
            MootAIMemoryProbe.identity(ofChild: candidate, holdingPeersOf: started.parentPipeFDs)
        }
        memory.attach(identity)
        childPackages = []
        free = [:]
        states = [:]
        started.readFrames { [weak self] event in
            switch event {
            case .frame(let response): await self?.received(response, serial: serial)
            case .ended(let reason, let pipeEnded):
                // A reading that ended with the pipe still open ended on a frame that does not decode.
                await self?.childEnded(serial: serial, reason: reason, pipeEnded: pipeEnded, protocolFault: !pipeEnded)
            }
        }
    }
}
#endif
