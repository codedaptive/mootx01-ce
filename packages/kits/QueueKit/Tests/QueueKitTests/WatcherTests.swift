// WatcherTests.swift
//
// Contract tests for Watcher.watchNewDirectory and Watcher.watchPoll.
//
// Contract under test:
//   C1. Every watcher calls onChange once AFTER it has attached (kqueue: after
//       the source is registered; poll: after its first snapshot; inotify: after
//       inotify_add_watch), then once per detected change.
//   C2. When the calling Task is cancelled, the watch ends and the function
//       RETURNS NORMALLY (no throw) when onChange does not throw, on every
//       path, including watchPoll. A Task already cancelled when it enters the
//       watch also returns promptly.
//   C3. The first error `onChange` throws ends the watch, and the watch
//       rethrows that error, on every path (kqueue, inotify, poll).
//
// Determinism:
//   No test orders events with a sleep. Each test waits on a CallCounter for the
//   onChange call it needs, or for the watch to end. Every wait carries the
//   5 s upper bound `watchUpperBound`. The bound only turns a hung watch into a
//   recorded failure; no assertion depends on how quickly an event arrives.
//   A watch that does not return is never awaited. The test cancels its Task,
//   records the failure, and returns, so the test process is not blocked.
//
// Platform coverage:
//   Darwin  — watchNewDirectory uses the kqueue path. The kqueue-specific tests
//             (kqueueWatchReturnsWhenTaskCancelled, kqueueSeesJobWrittenDuringInitialDrain)
//             compile on Darwin only.
//   Linux   — watchNewDirectory uses the inotify path. Linux twins of those two
//             tests are in WatcherLinuxTests, inside `#if os(Linux)`.
//   All     — watchPoll is called directly, so the poll path is covered everywhere.

import Testing
import Foundation
@testable import QueueKit
import QueueKitSharedTestSupport

/// Upper bound for every wait in this file. A correct watcher answers far sooner.
/// Exceeding the bound is recorded as a failure instead of a hang.
private let watchUpperBound: Duration = .seconds(5)

// ── Cross-platform contract tests ────────────────────────────────────────────

@Suite("Watcher — directory-change wake source")
struct WatcherTests {

    // C1 through watchNewDirectory: the initial onChange is awaited, a file is
    // written, and a second onChange is required. The initial call is the
    // drain pass, which C1 places after attach, so the write is observed.
    @Test func watcherFiresOnNewFile() async throws {
        let dir = try makeQueueRoot()
        defer { try? FileManager.default.removeItem(at: dir) }

        let calls = CallCounter()
        let watchTask = startWatch(counter: calls) {
            try await Watcher.watchNewDirectory(at: dir) { await calls.record() }
        }
        defer { watchTask.cancel() }

        guard await calls.waitFor(count: 1, timeout: watchUpperBound) else {
            Issue.record("watchNewDirectory did not call onChange for its initial drain within 5 s")
            return
        }

        try "payload".write(
            to: dir.appendingPathComponent("test-job.txt"),
            atomically: true, encoding: .utf8)

        guard await calls.waitFor(count: 2, timeout: watchUpperBound) else {
            Issue.record("watchNewDirectory did not call onChange for a file written after its initial drain within 5 s")
            return
        }
    }

    // C1 through watchPoll called directly: the initial onChange follows the
    // first snapshot, so a file written after that call is a detected change
    // and must produce a second onChange.
    @Test func watchPollFallbackDetectsChange() async throws {
        let dir = try makeQueueRoot()
        defer { try? FileManager.default.removeItem(at: dir) }

        let calls = CallCounter()
        let pollTask = startWatch(counter: calls) {
            try await Watcher.watchPoll(at: dir) { await calls.record() }
        }
        defer { pollTask.cancel() }

        guard await calls.waitFor(count: 1, timeout: watchUpperBound) else {
            Issue.record("watchPoll did not call onChange after its first snapshot within 5 s")
            return
        }

        try "data".write(
            to: dir.appendingPathComponent("poll-test.txt"),
            atomically: true, encoding: .utf8)

        guard await calls.waitFor(count: 2, timeout: watchUpperBound) else {
            Issue.record("watchPoll did not call onChange for a file written after its first snapshot within 5 s")
            return
        }
    }

    // C2 for a Task cancelled before it enters the watch. The Task cancels
    // itself immediately before calling watchNewDirectory, so the watch starts
    // in the cancelled state and must return normally without waiting for an
    // event.
    @Test func watchReturnsWhenCancelledBeforeEntry() async throws {
        let dir = try makeQueueRoot()
        defer { try? FileManager.default.removeItem(at: dir) }

        let calls = CallCounter()
        let watchTask = startWatch(counter: calls) {
            withUnsafeCurrentTask { $0?.cancel() }
            try await Watcher.watchNewDirectory(at: dir) { await calls.record() }
        }
        defer { watchTask.cancel() }

        guard await calls.waitForEnd(timeout: watchUpperBound) else {
            Issue.record("watchNewDirectory entered with its task already cancelled did not return within 5 s")
            return
        }
        let error = await calls.endError
        #expect(error == nil, "watchNewDirectory threw \(String(describing: error)) when its task was cancelled before entry; C2 requires a normal return")
    }

    // C2 through watchPoll. The poll loop sleeps between snapshots, and
    // Task.sleep throws on cancellation. The watch must catch that and return
    // normally, not propagate CancellationError to the caller.
    @Test func watchPollReturnsNormallyWhenCancelled() async throws {
        let dir = try makeQueueRoot()
        defer { try? FileManager.default.removeItem(at: dir) }

        let calls = CallCounter()
        let pollTask = startWatch(counter: calls) {
            try await Watcher.watchPoll(at: dir) { await calls.record() }
        }
        defer { pollTask.cancel() }

        // C1: the first onChange follows the first snapshot. Waiting for it
        // means the watch is running its poll loop when the cancel arrives.
        guard await calls.waitFor(count: 1, timeout: watchUpperBound) else {
            Issue.record("watchPoll did not call onChange after its first snapshot within 5 s")
            return
        }

        pollTask.cancel()
        guard await calls.waitForEnd(timeout: watchUpperBound) else {
            Issue.record("watchPoll did not return within 5 s of its task being cancelled")
            return
        }
        let error = await calls.endError
        #expect(error == nil, "watchPoll threw \(String(describing: error)) on cancellation; C2 requires a normal return")
    }

    // A job written during the initial drain, through watchPoll. The first onChange writes
    // a job. C1 places that call after the first snapshot, so the job is a
    // change the next poll tick must report as a second onChange.
    @Test func watchPollSeesJobWrittenDuringInitialDrain() async throws {
        let dir = try makeQueueRoot()
        defer { try? FileManager.default.removeItem(at: dir) }
        let job = dir.appendingPathComponent("job-during-drain.txt")

        let calls = CallCounter()
        let pollTask = startWatch(counter: calls) {
            try await Watcher.watchPoll(at: dir) {
                let n = await calls.record()
                if n == 1 { writeJob(job) }
            }
        }
        defer { pollTask.cancel() }

        guard await calls.waitFor(count: 1, timeout: watchUpperBound) else {
            Issue.record("watchPoll did not call onChange after its first snapshot within 5 s")
            return
        }
        guard await calls.waitFor(count: 2, timeout: watchUpperBound) else {
            Issue.record("watchPoll did not call onChange for a job written during its first onChange, within 5 s")
            return
        }
    }

    // C3 through watchNewDirectory (kqueue on Darwin, inotify on Linux). The
    // first onChange writes a file; the call that file raises throws. The watch
    // must end with that error, so the error from an event-driven call, not
    // only the initial one, is surfaced.
    @Test func watchNewDirectoryRethrowsOnChangeError() async throws {
        let dir = try makeQueueRoot()
        defer { try? FileManager.default.removeItem(at: dir) }
        let job = dir.appendingPathComponent("job-throw.txt")

        let calls = CallCounter()
        let watchTask = startWatch(counter: calls) {
            try await Watcher.watchNewDirectory(at: dir) {
                let n = await calls.record()
                if n == 1 { writeJob(job) } else { throw OnChangeFailure.boom }
            }
        }
        defer { watchTask.cancel() }

        guard await calls.waitForEnd(timeout: watchUpperBound) else {
            Issue.record("watchNewDirectory kept running after onChange threw")
            return
        }
        #expect(await calls.endError as? OnChangeFailure == .boom)
        #expect(await calls.count == 2)
    }

    // C3 through watchPoll called directly: the same sequence on the poll path.
    @Test func watchPollRethrowsOnChangeError() async throws {
        let dir = try makeQueueRoot()
        defer { try? FileManager.default.removeItem(at: dir) }
        let job = dir.appendingPathComponent("job-throw.txt")

        let calls = CallCounter()
        let pollTask = startWatch(counter: calls) {
            try await Watcher.watchPoll(at: dir) {
                let n = await calls.record()
                if n == 1 { writeJob(job) } else { throw OnChangeFailure.boom }
            }
        }
        defer { pollTask.cancel() }

        guard await calls.waitForEnd(timeout: watchUpperBound) else {
            Issue.record("watchPoll kept running after onChange threw")
            return
        }
        #expect(await calls.endError as? OnChangeFailure == .boom)
        #expect(await calls.count == 2)
    }

    // ── Darwin: kqueue path ─────────────────────────────────────────────────

    #if canImport(Darwin)

    // C2 through the kqueue path. The first onChange (fired after the source is
    // registered, per C1) confirms the watch is attached. Then the Task is
    // cancelled, and the watch must return normally within the bound.
    @Test func kqueueWatchReturnsWhenTaskCancelled() async throws {
        let dir = try makeQueueRoot()
        defer { try? FileManager.default.removeItem(at: dir) }

        let calls = CallCounter()
        let watchTask = startWatch(counter: calls) {
            try await Watcher.watchNewDirectory(at: dir) { await calls.record() }
        }
        defer { watchTask.cancel() }

        guard await calls.waitFor(count: 1, timeout: watchUpperBound) else {
            Issue.record("watchNewDirectory did not call onChange within 5 s")
            return
        }

        watchTask.cancel()
        guard await calls.waitForEnd(timeout: watchUpperBound) else {
            Issue.record("watchNewDirectory did not return within 5 s of its task being cancelled")
            return
        }
        let error = await calls.endError
        #expect(error == nil, "watchNewDirectory threw \(String(describing: error)) on cancellation; C2 requires a normal return")
    }

    // A job written during the initial drain, through the kqueue path. The first onChange
    // writes a job. C1 places that call after the kqueue source is registered,
    // so the write must produce a kqueue event and a second onChange.
    @Test func kqueueSeesJobWrittenDuringInitialDrain() async throws {
        let dir = try makeQueueRoot()
        defer { try? FileManager.default.removeItem(at: dir) }
        let job = dir.appendingPathComponent("job-during-drain.txt")

        let calls = CallCounter()
        let watchTask = startWatch(counter: calls) {
            try await Watcher.watchNewDirectory(at: dir) {
                let n = await calls.record()
                if n == 1 { writeJob(job) }
            }
        }
        defer { watchTask.cancel() }

        guard await calls.waitFor(count: 1, timeout: watchUpperBound) else {
            Issue.record("watchNewDirectory did not call onChange for its initial drain within 5 s")
            return
        }
        guard await calls.waitFor(count: 2, timeout: watchUpperBound) else {
            Issue.record("no second onChange within 5 s of a job written during the first onChange; the job was missed between the initial drain and the kqueue attach")
            return
        }
    }

    #endif
}

// ── Linux-only: inotify-evented path ─────────────────────────────────────────
// These tests compile and run only on Linux. On Darwin the `#if os(Linux)`
// directive excludes this block from compilation entirely.
//
// The Linux twins of the Darwin kqueue tests use the same contract. The
// inotify loop wakes on events and checks Task.isCancelled on each 500 ms
// poll timeout.

#if os(Linux)
@Suite("Watcher — Linux inotify-evented path")
struct WatcherLinuxTests {

    // Linux twin of kqueueWatchReturnsWhenTaskCancelled (C2 on the inotify path).
    // The first onChange confirms the watch is attached. Cancelling the Task
    // must end the watch with a normal return.
    @Test func linuxInotifyReturnsWhenTaskCancelled() async throws {
        let dir = try makeQueueRoot()
        defer { try? FileManager.default.removeItem(at: dir) }

        let calls = CallCounter()
        let watchTask = startWatch(counter: calls) {
            try await Watcher.watchNewDirectory(at: dir) { await calls.record() }
        }
        defer { watchTask.cancel() }

        guard await calls.waitFor(count: 1, timeout: watchUpperBound) else {
            Issue.record("inotify watcher did not call onChange within 5 s")
            return
        }

        watchTask.cancel()
        guard await calls.waitForEnd(timeout: watchUpperBound) else {
            Issue.record("inotify watcher did not return within 5 s of its task being cancelled")
            return
        }
        let error = await calls.endError
        #expect(error == nil, "watchNewDirectory threw \(String(describing: error)) on cancellation; C2 requires a normal return")
    }

    // Linux twin of kqueueSeesJobWrittenDuringInitialDrain. The job is written
    // inside the first onChange. C1 places that call after inotify_add_watch,
    // so the job's IN_CREATE / IN_MOVED_TO event must produce a second onChange.
    @Test func linuxInotifySeesJobWrittenDuringInitialDrain() async throws {
        let dir = try makeQueueRoot()
        defer { try? FileManager.default.removeItem(at: dir) }
        let job = dir.appendingPathComponent("job-during-drain.txt")

        let calls = CallCounter()
        let watchTask = startWatch(counter: calls) {
            try await Watcher.watchNewDirectory(at: dir) {
                let n = await calls.record()
                if n == 1 { writeJob(job) }
            }
        }
        defer { watchTask.cancel() }

        guard await calls.waitFor(count: 1, timeout: watchUpperBound) else {
            Issue.record("inotify watcher did not call onChange for its initial drain within 5 s")
            return
        }
        guard await calls.waitFor(count: 2, timeout: watchUpperBound) else {
            Issue.record("no second onChange within 5 s of a job written during the first onChange; the job was missed between the initial drain and the inotify attach")
            return
        }
    }

    // A file written after the initial onChange must produce a second onChange
    // through the inotify path. The measured latency is printed for CI
    // diagnostics only. It is not asserted, because the inotify loop's 500 ms
    // poll timeout makes worst-case latency non-deterministic.
    @Test func linuxInotifyDeliversSecondCall() async throws {
        let dir = try makeQueueRoot()
        defer { try? FileManager.default.removeItem(at: dir) }

        let calls = CallCounter()
        let watchTask = startWatch(counter: calls) {
            try await Watcher.watchNewDirectory(at: dir) { await calls.record() }
        }
        defer { watchTask.cancel() }

        guard await calls.waitFor(count: 1, timeout: watchUpperBound) else {
            Issue.record("inotify watcher did not call onChange for its initial drain within 5 s")
            return
        }

        let writeTime = ContinuousClock.now
        try "inotify".write(
            to: dir.appendingPathComponent("inotify-job.txt"),
            atomically: true, encoding: .utf8)

        guard await calls.waitFor(count: 2, timeout: watchUpperBound) else {
            Issue.record("inotify watcher did not call onChange for a file written after its initial drain within 5 s")
            return
        }
        print("inotify onChange latency: \(ContinuousClock.now - writeTime)")
    }

    // Poll-fallback path contract on Linux: watchPoll, called directly as it is
    // when inotify is unavailable, must call onChange after its first snapshot
    // and again after a file is written.
    @Test func linuxPollFallbackCoversInotifyGap() async throws {
        let dir = try makeQueueRoot()
        defer { try? FileManager.default.removeItem(at: dir) }

        let calls = CallCounter()
        let pollTask = startWatch(counter: calls) {
            try await Watcher.watchPoll(at: dir) { await calls.record() }
        }
        defer { pollTask.cancel() }

        guard await calls.waitFor(count: 1, timeout: watchUpperBound) else {
            Issue.record("watchPoll did not call onChange after its first snapshot within 5 s on Linux")
            return
        }

        try "fallback".write(
            to: dir.appendingPathComponent("linux-poll.txt"),
            atomically: true, encoding: .utf8)

        guard await calls.waitFor(count: 2, timeout: watchUpperBound) else {
            Issue.record("watchPoll did not call onChange for a file written after its first snapshot within 5 s on Linux")
            return
        }
    }
}
#endif  // os(Linux)

// ── Test helpers ─────────────────────────────────────────────────────────────

/// The error a C3 test's onChange throws.
private enum OnChangeFailure: Error, Equatable { case boom }

/// Counts the onChange calls one watch makes and records how that watch ended.
///
/// `waitFor(count:timeout:)` and `waitForEnd(timeout:)` suspend on a continuation
/// that is resumed as soon as the condition holds. Each wait also has a timeout
/// task that acts as an upper bound: if it expires first, the wait resolves to
/// false. A watch that never reaches the condition therefore fails its test
/// instead of hanging the test process.
private actor CallCounter {
    private enum Condition {
        case callsAtLeast(Int)
        case ended
    }

    private struct Waiter {
        let id: UUID
        let condition: Condition
        let continuation: CheckedContinuation<Bool, Never>
        let timeoutTask: Task<Void, Never>
    }

    private(set) var count = 0
    private(set) var ended = false
    /// The error the watch threw, or nil when it returned normally. Read only
    /// after `waitForEnd` has returned true.
    private(set) var endError: (any Error)?
    private var waiters: [Waiter] = []

    /// Records one onChange call and returns the running total, so a callback
    /// can tell its first call from later ones.
    @discardableResult
    func record() -> Int {
        count += 1
        resumeSatisfied()
        return count
    }

    /// Records that the watch returned (`error` is nil) or threw (`error` is set).
    func recordEnd(error: (any Error)?) {
        ended = true
        endError = error
        resumeSatisfied()
    }

    /// True once at least `target` onChange calls have been recorded. False if
    /// `timeout` elapses first.
    func waitFor(count target: Int, timeout: Duration) async -> Bool {
        await wait(for: .callsAtLeast(target), timeout: timeout)
    }

    /// True once the watch has returned or thrown. False if `timeout` elapses first.
    func waitForEnd(timeout: Duration) async -> Bool {
        await wait(for: .ended, timeout: timeout)
    }

    private func isSatisfied(_ condition: Condition) -> Bool {
        switch condition {
        case .callsAtLeast(let target): return count >= target
        case .ended: return ended
        }
    }

    private func wait(for condition: Condition, timeout: Duration) async -> Bool {
        if isSatisfied(condition) { return true }
        let id = UUID()
        return await withCheckedContinuation { (continuation: CheckedContinuation<Bool, Never>) in
            // The timeout task resolves this waiter to false only if the
            // condition is still unmet when it fires. resumeSatisfied cancels
            // it when the condition is met first.
            let timeoutTask = Task {
                do {
                    try await Task.sleep(for: timeout)
                } catch {
                    return  // cancelled because the condition was met first
                }
                self.expire(id)
            }
            waiters.append(Waiter(
                id: id, condition: condition,
                continuation: continuation, timeoutTask: timeoutTask))
        }
    }

    /// Resumes every waiter whose condition now holds, and keeps the rest.
    private func resumeSatisfied() {
        var pending: [Waiter] = []
        for waiter in waiters {
            if isSatisfied(waiter.condition) {
                waiter.timeoutTask.cancel()
                waiter.continuation.resume(returning: true)
            } else {
                pending.append(waiter)
            }
        }
        waiters = pending
    }

    /// Resolves the waiter with `id` to false. Does nothing if it was already resolved.
    private func expire(_ id: UUID) {
        guard let index = waiters.firstIndex(where: { $0.id == id }) else { return }
        waiters.remove(at: index).continuation.resume(returning: false)
    }
}

/// Runs `watch` in an unstructured Task and reports how it ended to `counter`.
/// Tests never await the returned Task. A watch that does not return on
/// cancellation would hang the test, so tests wait on `counter.waitForEnd`.
private func startWatch(
    counter: CallCounter,
    _ watch: @escaping @Sendable () async throws -> Void
) -> Task<Void, Never> {
    Task {
        do {
            try await watch()
            await counter.recordEnd(error: nil)
        } catch {
            await counter.recordEnd(error: error)
        }
    }
}

/// Writes a small job file. Called from inside onChange, so a failure is
/// recorded as a test issue instead of thrown.
private func writeJob(_ url: URL) {
    do {
        try "job".write(to: url, atomically: true, encoding: .utf8)
    } catch {
        Issue.record("could not write \(url.lastPathComponent): \(error)")
    }
}
