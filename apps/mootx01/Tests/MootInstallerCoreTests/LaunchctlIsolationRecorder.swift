// LaunchctlIsolationRecorder.swift
//
// Test double for the launchctl executor seam.
// Part of the launchctl-isolation tests: the policy, coverage and file invariant
// are described in LaunchctlIsolationTestsSupport.swift.

#if os(macOS)

import Foundation
import Testing
@testable import MootInstallerCore

// MARK: - Recorder

/// Records every argument vector handed to the executor. It answers `print`
/// with "not loaded" (exit 1) and every other verb with success (exit 0), so a
/// call that reaches the executor is visible, and no answer looks like a live
/// job to the status check.
final class LaunchctlIsolationRecorder: @unchecked Sendable {
    private let lock = NSLock()
    private var recorded: [[String]] = []

    /// Every argument vector seen so far, in call order.
    var calls: [[String]] { lock.withLock { recorded } }

    /// The executor to install with `LaunchAgent.$launchctlExecutor`. Computed,
    /// not stored, so no closure holds a reference cycle back to this recorder.
    var executor: LaunchAgent.LaunchctlExecutor {
        return { args in
            self.record(args)
            if args.first == "print" { return (code: 1, output: "") }
            return (code: 0, output: "")
        }
    }

    private func record(_ args: [String]) {
        lock.withLock { recorded.append(args) }
    }
}

#endif
