// ProcessClaudeCLIRunner.swift
//
// The default `claude` CLI runner: a bounded child process with nulled stdio.

import Foundation
#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#endif

/// Default runner: shells out to `claude` resolved via `/usr/bin/env`
/// (Foundation's `Process.executableURL` requires an absolute path — it does
/// not search PATH itself — so `env` is the standard way to get PATH
/// resolution). `env` itself exits nonzero when `claude` is not found, which
/// this reports as `false`, identical to a nonzero exit from `claude` itself.
/// `env` resolves PATH binaries only — a shell alias or function named
/// `claude` (no PATH binary) is invisible to it, so an alias-only setup
/// falls into this same CLI-absent `false` fallback.
///
/// The child runs with stdin, stdout, AND stderr nulled, and is bounded by
/// `timeoutSeconds`. Both are load-bearing: the installer's own output is
/// the only thing the user sees, so a `claude` that decides to prompt
/// (first-run onboarding, consent, an update question) would otherwise read
/// from the inherited terminal with its question invisible — the install
/// appears to hang forever (observed on a brew-migrated machine).
/// Nulled stdin turns any such prompt into immediate EOF, and the timeout
/// catches non-prompt stalls (network, lock). Both surface as `false`,
/// which callers treat exactly like a nonzero exit: print the
/// run-`claude plugin update`-yourself fallback and continue the install.
public struct ProcessClaudeCLIRunner: ClaudeCLIRunning {
    public init() {}

    /// Upper bound on one `claude` invocation. `claude plugin update`
    /// normally finishes in seconds; 60s leaves room for a slow network
    /// fetch while still guaranteeing the installer returns.
    static let timeoutSeconds: TimeInterval = 60

    public func run(arguments: [String]) -> Bool {
        let proc = Process()
        proc.executableURL = URL(fileURLWithPath: "/usr/bin/env")
        proc.arguments = ["claude"] + arguments
        proc.standardOutput = FileHandle.nullDevice
        proc.standardError = FileHandle.nullDevice
        proc.standardInput = FileHandle.nullDevice
        let finished = DispatchSemaphore(value: 0)
        proc.terminationHandler = { _ in finished.signal() }
        do {
            try proc.run()
        } catch {
            return false
        }
        if finished.wait(timeout: .now() + Self.timeoutSeconds) == .timedOut {
            // SIGTERM first; escalate to SIGKILL for a child that ignores it.
            // The short waits let terminationHandler fire so the process is
            // reaped rather than left as a zombie for the installer's lifetime.
            proc.terminate()
            if finished.wait(timeout: .now() + 5) == .timedOut {
                kill(proc.processIdentifier, SIGKILL)
                _ = finished.wait(timeout: .now() + 2)
            }
            return false
        }
        return proc.terminationStatus == 0
    }
}
