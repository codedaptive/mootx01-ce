// ProcessTerminationWaiter.swift
//
// One-shot MCP-over-stdio: the subprocess termination latch. Overview: McpOneShot.swift.

import Foundation

/// A one-shot latch for a `Process` termination callback.
///
/// The termination handler may run before the task reaches its waiter, so the
/// latch retains that signal until the continuation is installed. `NSLock`
/// also keeps the handler's arbitrary Foundation thread separate from Swift
/// task isolation.
final class ProcessTerminationWaiter: @unchecked Sendable {
    private let lock = NSLock()
    private var terminated = false
    private var continuation: CheckedContinuation<Void, Never>?

    func signalTermination() {
        let continuation = lock.withLock { () -> CheckedContinuation<Void, Never>? in
            guard !terminated else { return nil }
            terminated = true
            defer { self.continuation = nil }
            return self.continuation
        }
        continuation?.resume()
    }

    func waitForTermination() async {
        await withCheckedContinuation { continuation in
            let resumeImmediately = lock.withLock {
                if terminated {
                    return true
                }
                self.continuation = continuation
                return false
            }
            if resumeImmediately {
                continuation.resume()
            }
        }
    }
}
