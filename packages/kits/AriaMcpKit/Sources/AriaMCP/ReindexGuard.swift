/// Actor-isolated concurrency guard for reindex.
/// Prevents multiple concurrent reindex runs — a second call returns
/// immediately with "already running" instead of spawning a duplicate.
actor ReindexGuard {
    private var running = false
    func tryStart() -> Bool {
        if running { return false }
        running = true
        return true
    }
    func finish() { running = false }
}
