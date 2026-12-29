// DaemonServiceManager.swift
//
// Reads, starts and stops the daemon's launchd job for the service routes
// (MOOT_MGR_SPEC §17.4, routed under §17.1's `/api/lane/`). It calls launchctl,
// never the daemon. Each step is one launchctl call whose outcome is checked
// before the next; a failure ends the sequence with no later call.
//
// Start and stop share one in-flight slot: while one runs, another start or
// stop answers `busy` at once with no launchctl call (no queue). The state read
// is not serialized. Start is one `bootstrap` and one `kickstart` at most, each
// checked, with no retries. Stop is one `bootout`: under KeepAlive a `kill` would
// be undone by launchd, so the job is unloaded; it answers on bootout's status
// without waiting for launchd to finish the teardown.

import Foundation

/// The daemon job's state, start and stop through launchctl.
public actor DaemonServiceManager {
    private let launchctl: any LaunchctlRunning
    private let target: DaemonServiceTarget
    private let fileExists: @Sendable (String) -> Bool
    private var changeInFlight = false

    init(
        launchctl: any LaunchctlRunning = SystemLaunchctl(),
        target: DaemonServiceTarget = .current(),
        fileExists: @escaping @Sendable (String) -> Bool = { FileManager.default.fileExists(atPath: $0) }
    ) {
        self.launchctl = launchctl
        self.target = target
        self.fileExists = fileExists
    }

    /// The job's state from one `print`: exit 0 read as the job's state, exit
    /// 113 not loaded, any other status `launchctlFailed`.
    func state() async -> Result<DaemonServiceStatus, DaemonServiceFailure> {
        switch await call(DaemonServiceCommand.print(target)) {
        case let .failure(failure):
            .failure(failure)
        case let .success((0, output)):
            DaemonServiceStatus.parse(printOutput: output).map { .success($0) } ?? .failure(.launchctlUnreadable)
        case .success((113, _)):
            .success(.notLoaded)
        case .success:
            .failure(.launchctlFailed)
        }
    }

    /// Run the job: nothing if it runs, `kickstart` if it is loaded, else
    /// `bootstrap` from its plist then `kickstart`, or `notInstalled` when the
    /// plist is missing. Nil on success.
    func start() async -> DaemonServiceFailure? {
        guard !changeInFlight else { return .busy }
        changeInFlight = true
        defer { changeInFlight = false }
        let status: DaemonServiceStatus
        switch await state() {
        case let .success(read): status = read
        case let .failure(failure): return failure
        }
        if status.running { return nil }
        if !status.loaded {
            guard fileExists(target.plistPath) else { return .notInstalled }
            if let failure = await expectSuccess(DaemonServiceCommand.bootstrap(target)) { return failure }
        }
        return await expectSuccess(DaemonServiceCommand.kickstart(target))
    }

    /// Unload the job with one `bootout`. Exit 3 and 113 mean it was already
    /// unloaded, which is success too. Nil on success.
    func stop() async -> DaemonServiceFailure? {
        guard !changeInFlight else { return .busy }
        changeInFlight = true
        defer { changeInFlight = false }
        switch await call(DaemonServiceCommand.bootout(target)) {
        case let .failure(failure): return failure
        case .success((0, _)), .success((3, _)), .success((113, _)): return nil
        case .success: return .launchctlFailed
        }
    }

    /// Run `arguments`; nil when launchctl exits 0.
    private func expectSuccess(_ arguments: [String]) async -> DaemonServiceFailure? {
        switch await call(arguments) {
        case let .failure(failure): failure
        case .success((0, _)): nil
        case .success: .launchctlFailed
        }
    }

    /// Run `arguments` once: the exit status and stdout, or the failure a
    /// process that did not exit on its own maps to.
    private func call(_ arguments: [String]) async -> Result<(Int32, String), DaemonServiceFailure> {
        switch await launchctl.run(arguments) {
        case let .exited(status, output): .success((status, output))
        case .timedOut: .failure(.launchctlTimeout)
        case .outputTooLarge: .failure(.launchctlUnreadable)
        case .launchFailed: .failure(.launchctlFailed)
        }
    }
}
