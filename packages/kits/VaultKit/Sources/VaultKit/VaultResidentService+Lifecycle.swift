import Foundation
import OSLog

extension VaultResidentService {

    // MARK: - Lifecycle

    /// Start the service: snapshot the vault, run a startup resync that drains
    /// the vault edits made since that snapshot before its export, then begin
    /// watching from the drain's snapshot.
    ///
    /// Idempotent — calling `start()` when already running is a no-op.
    /// Throws `VaultResidentError.invalidPollInterval` when the vault poll
    /// interval, then the estate poll interval, is below 1 second, and
    /// `VaultResidentError.vaultNotFound` when the vault URL does not exist or
    /// is not a directory; a refused start leaves the service stopped.
    public func start() async throws {
        guard !running else { return }
        guard watcher.pollIntervalSeconds >= 1 else {
            throw VaultResidentError.invalidPollInterval(
                setting: "vault poll interval", seconds: watcher.pollIntervalSeconds)
        }
        guard estatePollSeconds >= 1 else {
            throw VaultResidentError.invalidPollInterval(setting: "estate poll interval", seconds: estatePollSeconds)
        }
        guard files.isDirectory() else {
            throw VaultResidentError.vaultNotFound(path: vaultURL.path)
        }
        running = true
        runToken = nextGeneration()
        let startingRun = runToken
        // A run that returns before its watcher and estate poll are both running
        // leaves the service stopped, so the next start() runs the startup resync.
        // A run a stop() or later start() superseded leaves that run's state alone.
        var started = false
        defer {
            if !started, runToken == startingRun { running = false }
        }
        guard await acquireCycle() else { return }
        defer { releaseCycle() }
        guard running, runToken == startingRun, !Task.isCancelled else { return }
        Self.log.info("VaultResidentService: starting (vault: \(self.vaultURL.lastPathComponent, privacy: .public), estatePollS: \(self.estatePollSeconds, privacy: .public))")

        // This snapshot is taken before the startup import reads the vault, so an
        // edit made after the import's read is a delta the startup resync drains
        // before its export writes the estate back.
        let watchBaseline = files.markdownModificationDates()
        // Classify and import offline vault edits before exporting the estate;
        // both directions stay inside this startup cycle gate.
        let drainedBaseline = await performStartupResync(since: watchBaseline)
        guard running, runToken == startingRun, !Task.isCancelled else { return }

        // The watcher starts from the startup drain's snapshot; the timer enters
        // the cycle gate before the watcher consumes any delta.
        try await watcher.start(onChange: { [weak self] changed, deleted in
            guard let self else { return }
            await self.handleVaultChange(changedPaths: changed, deletedPaths: deleted)
        }, onTick: { [weak self] in
            _ = await self?.checkVaultNow()
        }, baseline: drainedBaseline)
        guard running, runToken == startingRun, !Task.isCancelled else {
            await watcher.stop()
            return
        }

        // Begin estate-poll loop (estate→vault direction).
        let pollNs = UInt64(estatePollSeconds) * 1_000_000_000
        estateExportTask = Task { [weak self] in
            while !Task.isCancelled {
                do { try await Task.sleep(nanoseconds: pollNs) } catch { break }
                guard let self else { break }
                _ = await self.exportEstateNow()
            }
        }
        started = true
    }

    /// Stop scheduling cycles and immediately resume queued entries with zero reports.
    /// Idempotent; an already admitted cycle finishes without making `stop()` wait.
    public func stop() async {
        guard running else { return }
        running = false
        let waiters = cycleWaiters
        cycleWaiters.removeAll()
        for waiter in waiters { waiter.resume(returning: false) }
        estateExportTask?.cancel()
        estateExportTask = nil
        await watcher.stop()
        Self.log.info("VaultResidentService: stopped")
    }
}
