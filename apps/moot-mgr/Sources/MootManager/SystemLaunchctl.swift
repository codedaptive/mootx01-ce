// SystemLaunchctl.swift
//
// The production `LaunchctlRunning` (MOOT_MGR_SPEC §17.4): runs /bin/launchctl
// once per call, directly (no shell), with the argument array exactly as given
// and an empty environment. stdin and stderr are the null device; stdout is
// read on a dedicated thread, never the cooperative pool, up to a size cap.
// The call answers within its time bound whatever the process does: past the
// bound or the cap the process is terminated and the call answers at once.
// Nothing here logs the arguments or the output.
//
// Constructing one runs nothing; only `run(_:)` starts a process.

import Foundation

/// Runs `/bin/launchctl` under a time bound and an output cap.
struct SystemLaunchctl: LaunchctlRunning {
    /// The only executable production runs.
    static let executablePath = "/bin/launchctl"

    /// The production time bound, in seconds: a local launchd answers in well
    /// under a second, so 10 s is only reached when it is stuck.
    static let productionTimeout: TimeInterval = 10

    /// The production stdout cap, in bytes (64 KiB): a loaded job's `print` is
    /// about 2 KB, so more means the output is not a job's state.
    static let productionOutputCap = 65_536

    private let executablePath: String
    private let timeout: TimeInterval
    private let outputCap: Int

    /// The production runner: `executablePath`, `productionTimeout` and
    /// `productionOutputCap`.
    init() {
        self.init(executablePath: Self.executablePath, timeout: Self.productionTimeout,
                  outputCap: Self.productionOutputCap)
    }

    /// Another executable, bound and cap: integration tests of the bounds only.
    init(executablePath: String, timeout: TimeInterval, outputCap: Int) {
        self.executablePath = executablePath
        self.timeout = timeout
        self.outputCap = outputCap
    }

    func run(_ arguments: [String]) async -> LaunchctlOutcome {
        await withCheckedContinuation { continuation in
            LaunchctlRun(executablePath: executablePath, arguments: arguments, outputCap: outputCap,
                         continuation: continuation).start(timeout: timeout)
        }
    }
}

/// One launchctl process and the continuation it answers. The first of exit,
/// timeout and cap answers; the timeout and the cap also terminate the process.
/// `@unchecked Sendable`: the process and pipe are configured before `start`
/// and afterwards only terminated or read for their status, and the
/// continuation is taken under the lock, so it resumes exactly once.
private final class LaunchctlRun: @unchecked Sendable {
    private let process = Process()
    private let stdout = Pipe()
    private let exited = DispatchSemaphore(value: 0)
    private let outputCap: Int
    private let lock = NSLock()
    private var continuation: CheckedContinuation<LaunchctlOutcome, Never>?

    init(executablePath: String, arguments: [String], outputCap: Int,
         continuation: CheckedContinuation<LaunchctlOutcome, Never>) {
        self.outputCap = outputCap
        self.continuation = continuation
        process.executableURL = URL(fileURLWithPath: executablePath)
        process.arguments = arguments
        process.environment = [:]
        process.standardInput = FileHandle.nullDevice
        process.standardError = FileHandle.nullDevice
        process.standardOutput = stdout
    }

    /// Launch the process, arm the time bound and start the stdout reader.
    func start(timeout: TimeInterval) {
        process.terminationHandler = { [exited] _ in exited.signal() }
        do {
            try process.run()
        } catch {
            answer(.launchFailed)
            return
        }
        DispatchQueue.global().asyncAfter(deadline: .now() + timeout) { self.stop(.timedOut) }
        Thread { self.readOutput() }.start()
    }

    /// Read stdout to its end, then wait for the exit and answer it; stop as
    /// soon as more than `outputCap` bytes arrive. A read error ends the output
    /// where it stands.
    private func readOutput() {
        let handle = stdout.fileHandleForReading
        var output = Data()
        while let chunk = try? handle.read(upToCount: outputCap + 1 - output.count), !chunk.isEmpty {
            output.append(chunk)
            guard output.count <= outputCap else {
                stop(.outputTooLarge)
                return
            }
        }
        exited.wait()
        answer(.exited(status: process.terminationStatus, output: String(decoding: output, as: UTF8.self)))
    }

    /// Answer `outcome` and terminate the process, unless something answered first.
    private func stop(_ outcome: LaunchctlOutcome) {
        if answer(outcome) { process.terminate() }
    }

    /// Resume the continuation with `outcome` if nothing has; true when this call did.
    @discardableResult
    private func answer(_ outcome: LaunchctlOutcome) -> Bool {
        lock.lock()
        let pending = continuation
        continuation = nil
        lock.unlock()
        pending?.resume(returning: outcome)
        return pending != nil
    }
}
