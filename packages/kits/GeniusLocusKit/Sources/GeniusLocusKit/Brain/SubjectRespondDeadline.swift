// SubjectRespondDeadline.swift
//
// Bounds one model respond by a deadline. The respond runs in an
// unstructured task and the caller waits on a continuation that the first of
// three events resumes: the respond's result, the deadline's callback, or the
// caller's cancellation. A
// task group or `async let` would wait for every child on exit, so a model
// that ignores cancellation would still hold the caller; here the deadline
// cancels the respond task and drops its late result.

import Foundation
import Synchronization

enum SubjectRespondDeadline {

    /// The deadline is a Dispatch timer, never `Task.sleep` (S-686), on one
    /// private serial queue for every deadline, because a timer on a global
    /// queue was found not to fire while the cooperative pool was held.
    static let deadlineQueue = DispatchQueue(label: "GeniusLocusKit.SubjectRespondDeadline")

    /// The default schedule, and the engine's only clock.
    static let dispatchSchedule: SubjectDeadlineSchedule = { deadline, fire in
        let (seconds, attoseconds) = deadline.components
        let interval = Double(seconds) + Double(attoseconds) / 1e18
        deadlineQueue.asyncAfter(deadline: .now() + interval, execute: fire)
    }

    /// The respond's answer, or `SubjectProducerError.unavailable` when
    /// `schedule` fires first. The caller's cancellation cancels the respond
    /// task and throws `CancellationError` at once.
    static func respond(within deadline: Duration,
                        schedule: SubjectDeadlineSchedule,
                        _ respond: @escaping @Sendable () async throws -> String) async throws -> String {
        let race = Race()
        return try await withTaskCancellationHandler {
            try await withCheckedThrowingContinuation { continuation in
                race.install(continuation)
                race.attach(Task {
                    do { race.finish(.success(try await respond())) }
                    catch { race.finish(.failure(error)) }
                })
                schedule(deadline) {
                    race.finish(.failure(SubjectProducerError.unavailable(
                        reason: "no answer within \(deadline)")))
                }
            }
        } onCancel: {
            race.finish(.failure(CancellationError()))
        }
    }
}

/// The once-only resumption shared by the respond task, the deadline and the
/// caller's cancellation. The first `finish` wins: it resumes the caller (or,
/// when cancellation came before the continuation, keeps the outcome for
/// `install`) and cancels the respond task; every later `finish` is dropped.
private final class Race: Sendable {
    private struct State {
        var continuation: CheckedContinuation<String, any Error>?
        var task: Task<Void, Never>?
        var outcome: Result<String, any Error>?
    }

    private let state = Mutex(State())

    func install(_ continuation: CheckedContinuation<String, any Error>) {
        let early: Result<String, any Error>? = state.withLock { state in
            guard let outcome = state.outcome else {
                state.continuation = continuation
                return nil
            }
            return outcome
        }
        if let early { continuation.resume(with: early) }
    }

    func attach(_ task: Task<Void, Never>) {
        let finished = state.withLock { state in
            state.task = task
            return state.outcome != nil
        }
        if finished { task.cancel() }
    }

    func finish(_ outcome: Result<String, any Error>) {
        let won: (CheckedContinuation<String, any Error>?, Task<Void, Never>?)? = state.withLock { state in
            guard state.outcome == nil else { return nil }
            state.outcome = outcome
            defer { state.continuation = nil }
            return (state.continuation, state.task)
        }
        guard let (continuation, task) = won else { return }
        task?.cancel()
        continuation?.resume(with: outcome)
    }
}
