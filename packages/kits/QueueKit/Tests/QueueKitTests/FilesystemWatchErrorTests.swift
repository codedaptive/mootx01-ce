// FilesystemWatchErrorTests.swift
//
// Contract tests for the fail-closed drain of `FilesystemBackend.watch`
// (QUEUEKIT_SPEC B-3): a claim error during a drain pass, and an error thrown
// by the handler, end `watch` with that error. Neither is collapsed into an
// empty pass that leaves the watch running. A CancellationError reaching
// `watch` while its Task is cancelled is a normal return; one raised while the
// Task is not cancelled propagates like any other handler error.
//
// The second suite, `PersistenceKitWatchCancellationTests`, holds
// `PersistenceKitBackend.watch` to the same cancellation rule (cases (d) and
// (e) on that backend); it needs no fault seam.
//
// Fault seam (FilesystemBackend suite): `claim/` is set to mode 0o000, so the `new/` → `claim/` rename in
// the claim step fails with EACCES and surfaces as `QueueError.renameFailed`.
// Every test restores the mode before the directory is removed. Root bypasses
// directory permission checks, so the rename succeeds as root and the tests that
// use this seam are skipped when the effective uid is 0.
//
// Determinism: no test orders events with a sleep. (The one sleep in (d) is the
// cancellable call the handler is parked in, not an ordering wait.) Each test waits on a
// `WatchEnd` signal for the watch to return or throw, bounded by
// `watchErrorUpperBound`. The bound only turns a watch that keeps running into a
// recorded failure; no assertion depends on how quickly the error arrives.

import Testing
import Foundation
import SubstrateTypes
@testable import QueueKit
import QueueKitSharedTestSupport

/// Upper bound for every wait in this file. A correct watch ends far sooner.
private let watchErrorUpperBound: Duration = .seconds(10)

@Suite("FilesystemBackend.watch — fail-closed drain")
final class FilesystemWatchErrorTests {

    let root: URL

    init() throws {
        root = try makeQueueRoot()
    }

    deinit {
        // Restore the mode first: removal cannot descend into a 0o000 directory.
        try? FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: claimDir.path)
        try? FileManager.default.removeItem(at: root)
    }

    private var claimDir: URL { root.appendingPathComponent("claim") }

    /// Makes the claim rename fail: `new/` → `claim/` needs write access to `claim/`.
    private func lockClaimDirectory() throws {
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o000], ofItemAtPath: claimDir.path)
    }

    /// Root ignores the 0o000 mode, so the claim rename would succeed and the
    /// fault seam would inject nothing.
    private static var permissionSeamWorks: Bool { geteuid() != 0 }

    private static func isRenameFailed(_ error: (any Error)?) -> Bool {
        if case QueueError.renameFailed? = error as? QueueError { return true }
        return false
    }

    // (a) The initial drain's claim fails: `watch` throws `renameFailed` and
    // never calls the handler.
    @Test(.enabled(if: FilesystemWatchErrorTests.permissionSeamWorks,
                   "the 0o000 claim/ seam does not fail as root"))
    func watchThrowsWhenTheInitialDrainFails() async throws {
        let backend = try makeFilesystemBackend(root: root)
        try await backend.write(taggedJob("a"))
        try lockClaimDirectory()

        let end = WatchEnd()
        let calls = HandlerCalls()
        let task = startWatch(end) {
            try await backend.watch { _, _ in await calls.record() }
        }
        defer { task.cancel() }

        guard let error = await end.wait(timeout: watchErrorUpperBound) else {
            Issue.record("watch kept running after its initial drain failed")
            return
        }
        #expect(Self.isRenameFailed(error), "expected renameFailed, got \(String(describing: error))")
        #expect(await calls.count == 0)
    }

    // (b) A claim fails after the watch is running: the handler for job A locks
    // `claim/` and writes job B, so claiming B fails and `watch` throws
    // `renameFailed`. B is never handed out.
    @Test(.enabled(if: FilesystemWatchErrorTests.permissionSeamWorks,
                   "the 0o000 claim/ seam does not fail as root"))
    func watchThrowsWhenALaterDrainFails() async throws {
        let backend = try makeFilesystemBackend(root: root)
        try await backend.write(taggedJob("a"))
        let jobB = taggedJob("b")
        let claim = claimDir

        let end = WatchEnd()
        let calls = HandlerCalls()
        let task = startWatch(end) {
            try await backend.watch { _, _ in
                let n = await calls.record()
                guard n == 1 else { return }
                try FileManager.default.setAttributes(
                    [.posixPermissions: 0o000], ofItemAtPath: claim.path)
                try await backend.write(jobB)
            }
        }
        defer { task.cancel() }

        guard let error = await end.wait(timeout: watchErrorUpperBound) else {
            Issue.record("watch kept running after a later claim failed")
            return
        }
        #expect(Self.isRenameFailed(error), "expected renameFailed, got \(String(describing: error))")
        #expect(await calls.count == 1, "job B must not reach the handler")
    }

    @Test func watchRethrowsTheHandlerError() async throws {
        let backend = try makeFilesystemBackend(root: root)
        try await backend.write(taggedJob("a"))

        let end = WatchEnd()
        let task = startWatch(end) {
            try await backend.watch { _, _ in throw HandlerFailure.boom }
        }
        defer { task.cancel() }

        guard let error = await end.wait(timeout: watchErrorUpperBound) else {
            Issue.record("watch kept running after its handler threw")
            return
        }
        #expect(error as? HandlerFailure == .boom, "expected the handler's error, got \(String(describing: error))")
    }

    @Test func watchRethrowsAHandlerErrorRaisedOnALaterWake() async throws {
        let backend = try makeFilesystemBackend(root: root)

        let end = WatchEnd()
        let task = startWatch(end) {
            try await backend.watch { _, _ in throw HandlerFailure.boom }
        }
        defer { task.cancel() }

        try await backend.write(taggedJob("late"))

        guard let error = await end.wait(timeout: watchErrorUpperBound) else {
            Issue.record("watch kept running after its handler threw on a later job")
            return
        }
        #expect(error as? HandlerFailure == .boom, "expected the handler's error, got \(String(describing: error))")
    }

    @Test func watchReturnsNormallyWhenCancelledDuringTheHandler() async throws {
        let backend = try makeFilesystemBackend(root: root)
        try await backend.write(taggedJob("a"))

        let end = WatchEnd()
        let entered = Signal()
        let task = startWatch(end) {
            try await backend.watch { _, _ in
                await entered.fire()
                try await Task.sleep(for: .seconds(3600))
            }
        }
        defer { task.cancel() }

        guard await entered.wait(timeout: watchErrorUpperBound) else {
            Issue.record("the handler was not entered")
            return
        }
        task.cancel()

        guard let outcome = await end.wait(timeout: watchErrorUpperBound) else {
            Issue.record("watch kept running after its Task was cancelled")
            return
        }
        #expect(outcome is WatchEnd.Returned,
                "a cancelled watch must return normally, got \(String(describing: outcome))")
    }

    @Test func watchRethrowsACancellationErrorWhenTheTaskIsNotCancelled() async throws {
        let backend = try makeFilesystemBackend(root: root)
        try await backend.write(taggedJob("a"))

        let end = WatchEnd()
        let task = startWatch(end) {
            try await backend.watch { _, _ in throw CancellationError() }
        }
        defer { task.cancel() }

        guard let error = await end.wait(timeout: watchErrorUpperBound) else {
            Issue.record("watch kept running after its handler threw CancellationError")
            return
        }
        #expect(error is CancellationError,
                "expected the handler's CancellationError, got \(String(describing: error))")
    }
}

@Suite("PersistenceKitBackend.watch — cancellation (SPEC B-3)")
struct PersistenceKitWatchCancellationTests {

    @Test func watchReturnsNormallyWhenCancelledDuringTheHandler() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        try await backend.write(taggedJob("a"))

        let end = WatchEnd()
        let entered = Signal()
        let task = startWatch(end) {
            try await backend.watch { _, _ in
                await entered.fire()
                try await Task.sleep(for: .seconds(3600))
            }
        }
        defer { task.cancel() }

        guard await entered.wait(timeout: watchErrorUpperBound) else {
            Issue.record("the handler was not entered")
            return
        }
        task.cancel()

        guard let outcome = await end.wait(timeout: watchErrorUpperBound) else {
            Issue.record("watch kept running after its Task was cancelled")
            return
        }
        #expect(outcome is WatchEnd.Returned,
                "a cancelled watch must return normally, got \(String(describing: outcome))")
    }

    @Test func watchRethrowsACancellationErrorWhenTheTaskIsNotCancelled() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        try await backend.write(taggedJob("a"))

        let end = WatchEnd()
        let task = startWatch(end) {
            try await backend.watch { _, _ in throw CancellationError() }
        }
        defer { task.cancel() }

        guard let error = await end.wait(timeout: watchErrorUpperBound) else {
            Issue.record("watch kept running after its handler threw CancellationError")
            return
        }
        #expect(error is CancellationError,
                "expected the handler's CancellationError, got \(String(describing: error))")
    }
}

// ── Test helpers ─────────────────────────────────────────────────────────────

private enum HandlerFailure: Error, Equatable { case boom }

/// Counts handler calls; `record` returns the running total.
private actor HandlerCalls {
    private(set) var count = 0
    @discardableResult
    func record() -> Int {
        count += 1
        return count
    }
}

/// A one-shot signal a test waits on, with a bound.
///
/// `wait(timeout:)` returns true once `fire()` has been called, or false when
/// `timeout` passes first.
private actor Signal {
    private var fired = false
    private var waiters: [UUID: CheckedContinuation<Bool, Never>] = [:]

    func fire() {
        fired = true
        for continuation in waiters.values { continuation.resume(returning: true) }
        waiters = [:]
    }

    func wait(timeout: Duration) async -> Bool {
        if fired { return true }
        let id = UUID()
        return await withCheckedContinuation { continuation in
            waiters[id] = continuation
            Task {
                try? await Task.sleep(for: timeout)
                self.expire(id)
            }
        }
    }

    private func expire(_ id: UUID) {
        waiters.removeValue(forKey: id)?.resume(returning: false)
    }
}

/// Records how one watch ended and lets a test wait for that, with a bound.
///
/// `wait(timeout:)` returns the error the watch threw, `WatchEnd.returned` when it
/// returned normally, or nil when the watch is still running at `timeout`. The
/// timeout task only resolves a waiter that is still pending, so a watch that
/// never ends fails its test instead of hanging the process.
private actor WatchEnd {
    /// Stands in for "returned normally", so nil can mean "still running".
    struct Returned: Error {}
    static let returned: any Error = Returned()

    private var outcome: (any Error)?
    private var waiters: [UUID: CheckedContinuation<(any Error)?, Never>] = [:]

    func finish(_ error: (any Error)?) {
        let value = error ?? Self.returned
        outcome = value
        for continuation in waiters.values { continuation.resume(returning: value) }
        waiters = [:]
    }

    func wait(timeout: Duration) async -> (any Error)? {
        if let outcome { return outcome }
        let id = UUID()
        return await withCheckedContinuation { continuation in
            waiters[id] = continuation
            Task {
                try? await Task.sleep(for: timeout)
                self.expire(id)
            }
        }
    }

    private func expire(_ id: UUID) {
        waiters.removeValue(forKey: id)?.resume(returning: nil)
    }
}

/// Runs `watch` in an unstructured Task and reports how it ended to `end`.
private func startWatch(
    _ end: WatchEnd,
    _ watch: @escaping @Sendable () async throws -> Void
) -> Task<Void, Never> {
    Task {
        do {
            try await watch()
            await end.finish(nil)
        } catch {
            await end.finish(error)
        }
    }
}
