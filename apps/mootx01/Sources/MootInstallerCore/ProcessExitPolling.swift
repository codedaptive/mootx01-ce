import Foundation
#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#endif

extension Process {
    /// Blocks until the child has exited. Call only after `run()` succeeded.
    ///
    /// It reads the exit from `isRunning`, never the run loop, so it returns on
    /// any thread. 10 ms is the poll interval, not a deadline: the wait has no
    /// bound.
    ///
    /// In swift-corelibs-foundation (Linux), `isRunning` turns false only after
    /// `waitpid` has reaped the child and the termination status and reason are
    /// stored (Process.swift: the reap callback, then `terminateRunLoop`).
    /// Darwin's Foundation is closed source, so there the same ordering is
    /// relied on, not shown by source.
    package func waitUntilExitByPolling() {
        while isRunning { usleep(10_000) }
    }
}
