// CoreAICallGate+Wait.swift
//
// The bounded wait of `CoreAICallGate`: the op's task, the overrun timer, the
// first-of-three decision. The outcome and the one-shot that carry it:
// `Outcome.swift` and `OneShot.swift`. Why the wait is built this way:
// `CoreAICallGate.swift`.

import Dispatch

extension CoreAICallGate {

    /// Starts `op` as an unstructured task on the gate's executor. Left running when it loses: a Core AI call
    /// cannot be cancelled, and the cancel sent to it is best effort.
    private static func task<T: Sendable, V: Sendable>(
        _ op: @escaping @Sendable () async throws -> T, _ wrap: @escaping @Sendable (Outcome<T>) -> V
    ) -> (OneShot<V>) -> Task<Void, Never> {
        { shot in Task(executorPreference: executor) { shot.finish(wrap(await Outcome { try await op() })) } }
    }

    /// Starts the overrun timer for `shot`. Off the gate's executor, whose threads stuck calls hold; on
    /// `timerExecutor` (in the product `CoreAITimerExecutor.shared`), so the timer's fire, resume and
    /// finish(.overrun) run on its serial queue, off the gate's executor and the cooperative pool. Formed in a
    /// synchronous nonisolated function, as `task(_:)` is, so the task never inherits a caller's actor.
    private static func timer<T: Sendable>(
        bound: Duration, sleep: @escaping @Sendable (Duration) async throws -> Void, shot: OneShot<BoundedOutcome<T>>
    ) -> Task<Void, Never> {
        Task(executorPreference: timerExecutor) {
            do { try await sleep(bound) } catch { return }  // cancelled: the op or the caller came first
            shot.finish(.overrun)
        }
    }

    nonisolated(nonsending) static func decide<T: Sendable>(
        bound: Duration, sleep: @escaping @Sendable (Duration) async throws -> Void,
        _ op: @escaping @Sendable () async throws -> T
    ) async -> BoundedOutcome<T> {
        await wait(cancelled: .ended(.cancelled), launch: task(op) { .ended($0) }) { shot in
            timer(bound: bound, sleep: sleep, shot: shot)
        }
    }

    nonisolated(nonsending) static func decide<T: Sendable>(_ op: @escaping @Sendable () async throws -> T)
        async -> Outcome<T> {
        await wait(cancelled: .cancelled, launch: task(op) { $0 }, timer: nil)
    }

    /// Waits for the first of `launch`'s op, the timer and the caller's cancellation. An already cancelled caller
    /// starts nothing. The wait runs under a task-executor preference for `waitExecutor`; after it the caller
    /// continues on its caller's executor (`nonisolated(nonsending)`; the pool for a nonisolated caller).
    private nonisolated(nonsending) static func wait<V: Sendable>(
        cancelled: V, launch: (OneShot<V>) -> Task<Void, Never>, timer: ((OneShot<V>) -> Task<Void, Never>)?
    ) async -> V {
        if Task.isCancelled { return cancelled }
        let shot = OneShot<V>()
        let work = launch(shot)
        let timer = timer?(shot)
        let outcome = await withTaskExecutorPreference(waitExecutor) {
            await withTaskCancellationHandler {
                await withCheckedContinuation { waiter in
                    shot.install(waiter)
                    if Task.isCancelled { shot.finish(cancelled) }
                }
            } onCancel: {
                shot.finish(cancelled)
            }
        }
        timer?.cancel()
        work.cancel()
        return outcome
    }
}
