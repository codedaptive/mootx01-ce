extension VaultResidentService {

    // MARK: - Cycle serialization

    /// Number of cycle entries queued behind the active cycle, for lifecycle tests.
    var waitingCycleCount: Int { cycleWaiters.count }

    /// Admit one complete cycle, or queue it FIFO without blocking the actor executor.
    /// Only entry points acquire: nested drains, imports and write-backs use ungated cores.
    func acquireCycle() async -> Bool {
        guard running, !Task.isCancelled else { return false }
        if !cycleActive {
            cycleActive = true
            return true
        }
        return await withCheckedContinuation { cycleWaiters.append($0) }
    }

    /// Transfer the cycle to its next waiter, or leave the gate idle.
    func releaseCycle() {
        guard !cycleWaiters.isEmpty else {
            cycleActive = false
            return
        }
        cycleWaiters.removeFirst().resume(returning: true)
    }

    /// The next value of the actor's monotonic generation counter.
    func nextGeneration() -> UInt64 {
        generation += 1
        return generation
    }

    // MARK: - Cycle entry points (watcher tick, estate loop, tests) and the vault poll

    /// Run one vault poll and apply its deltas as a complete serialized cycle.
    /// The timed watcher tick enters here before `VaultWatcher.checkNow` polls.
    /// Return this call's own import counts, conflicts and blocked deletions, or
    /// zero counts when stopped, cancelled before admission, or unchanged.
    @discardableResult
    func checkVaultNow() async -> ReconcileReport {
        guard await acquireCycle() else { return ReconcileReport() }
        defer { releaseCycle() }
        guard running, !Task.isCancelled else { return ReconcileReport() }
        return await pollVault()
    }

    /// Poll inside the caller's admitted cycle; retain only this poll's report.
    func pollVault() async -> ReconcileReport {
        let token = nextGeneration()
        await ResidentPollContext.$token.withValue(token) {
            await watcher.checkNow()
        }
        return pollReports.removeValue(forKey: token) ?? ReconcileReport()
    }

    /// Run one serialized estate tick, returning exported-note counts plus conflicts
    /// and blocked deletions from its vault drain and any failed-import retry.
    /// No-op with zero counts while stopped or cancelled before cycle admission.
    @discardableResult
    func exportEstateNow() async -> ReconcileReport {
        guard await acquireCycle() else { return ReconcileReport() }
        defer { releaseCycle() }
        guard running, !Task.isCancelled else { return ReconcileReport() }
        return await exportEstateToVault(label: "estate-poll")
    }
}
