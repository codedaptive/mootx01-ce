// MultiEstateMountCompletion.swift
//
// The completion handoff `MultiEstateMountCLI.run` waits on, bounded by its timeout.

#if os(macOS)
import ArgumentParser
import Foundation
import MootInstallerCore
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

/// Delivers the run's completion to one waiter, or nil when its timeout wins.
final class MultiEstateMountCompletion: @unchecked Sendable {
    private struct State {
        var code: Int32?
        var continuation: CheckedContinuation<Int32?, Never>?
        var timer: Task<Void, Never>?
    }

    private let lock = NSLock()
    private var state = State()

    func finish(_ value: Int32) {
        let (continuation, timer) = lock.withLock {
            state.code = value
            let waiting = (state.continuation, state.timer)
            state.continuation = nil
            state.timer = nil
            return waiting
        }
        timer?.cancel()
        continuation?.resume(returning: value)
    }

    func wait(timeout: Duration) async -> Int32? {
        await withCheckedContinuation { continuation in
            let code = lock.withLock { () -> Int32? in
                if let code = state.code { return code }
                state.continuation = continuation
                state.timer = Task {
                    try? await Task.sleep(for: timeout)
                    let waiting = self.lock.withLock {
                        let waiting = self.state.continuation
                        self.state.continuation = nil
                        self.state.timer = nil
                        return waiting
                    }
                    waiting?.resume(returning: nil)
                }
                return nil
            }
            if let code { continuation.resume(returning: code) }
        }
    }
}

#endif
