// IntellectusTestLock.swift
//
// A process-wide readers/writer lock for the global Intellectus gate and sink.
// The end-to-end test installs a sink, enables telemetry and asserts exact event
// counts, so it holds the lock exclusively. Tests that only emit GLK telemetry
// through provisioning, quiesce or drain hold it shared: they may run together,
// but never during the exclusive test's enabled window, where their emissions
// would become foreign samples in its sink.
//
// Swift Testing runs tests across suites concurrently; .serialized only orders
// tests within one suite. Both modes therefore use this one process-wide actor.
// Only the exclusive helper resets Intellectus before releasing the lock; shared
// holders never mutate the singleton.

import Foundation
import IntellectusLib

/// Cooperative readers/writer mutex. Waiters suspend without blocking a thread.
actor IntellectusTestMutex {
    private var exclusiveHeld = false
    private var sharedHolders = 0
    private var waiters: [(exclusive: Bool, continuation: CheckedContinuation<Void, Never>)] = []

    private func canEnter(exclusive: Bool) -> Bool {
        exclusive ? (!exclusiveHeld && sharedHolders == 0) : !exclusiveHeld
    }

    private func enter(exclusive: Bool) {
        if exclusive { exclusiveHeld = true } else { sharedHolders += 1 }
    }

    /// Acquire in the requested mode, suspending until it may enter.
    func acquire(exclusive: Bool) async {
        if canEnter(exclusive: exclusive) {
            enter(exclusive: exclusive)
            return
        }
        await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
            waiters.append((exclusive, continuation))
        }
    }

    /// Release in the acquired mode, admitting one writer or concurrent readers.
    func release(exclusive: Bool) {
        if exclusive { exclusiveHeld = false } else { sharedHolders -= 1 }
        // Record each admission before resuming its continuation, so an exclusive
        // waiter cannot enter while any admitted shared holder is still running.
        var index = 0
        while index < waiters.count {
            let next = waiters[index]
            if canEnter(exclusive: next.exclusive) {
                waiters.remove(at: index)
                enter(exclusive: next.exclusive)
                next.continuation.resume()
            } else {
                index += 1
            }
        }
    }
}

/// Every singleton-mutating or GLK-telemetry-emitting test shares this instance.
let intellectusTestMutex = IntellectusTestMutex()

/// Run exclusively and restore disabled + NoOpSink on success or failure.
/// Reset before the awaited release so every subsequent holder starts clean.
func withIntellectusLock<T>(_ body: () async throws -> T) async rethrows -> T {
    await intellectusTestMutex.acquire(exclusive: true)
    do {
        let value = try await body()
        Intellectus.setEnabled(false)
        Intellectus.install(sink: NoOpSink.shared)
        await intellectusTestMutex.release(exclusive: true)
        return value
    } catch {
        Intellectus.setEnabled(false)
        Intellectus.install(sink: NoOpSink.shared)
        await intellectusTestMutex.release(exclusive: true)
        throw error
    }
}

/// Run a telemetry-only body alongside other shared holders, never a writer.
/// The singleton is untouched, including when the body throws.
func withSharedIntellectusLock<T>(_ body: () async throws -> T) async rethrows -> T {
    await intellectusTestMutex.acquire(exclusive: false)
    do {
        let value = try await body()
        await intellectusTestMutex.release(exclusive: false)
        return value
    } catch {
        await intellectusTestMutex.release(exclusive: false)
        throw error
    }
}
