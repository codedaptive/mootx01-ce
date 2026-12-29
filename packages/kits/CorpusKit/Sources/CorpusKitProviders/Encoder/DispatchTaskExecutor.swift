// DispatchTaskExecutor.swift
//
// The task executor `CoreAICallGate` runs its Core AI calls and its waits on:
// a Dispatch queue the caller chooses, never the cooperative pool.

import Dispatch

/// A task executor on a Dispatch queue, so its jobs (a stuck Core AI call, a wait's resume) hold a Dispatch thread,
/// not a pool one.
final class DispatchTaskExecutor: TaskExecutor {
    private let queue: DispatchQueue

    init(_ queue: DispatchQueue) { self.queue = queue }

    func enqueue(_ job: consuming ExecutorJob) {
        let job = UnownedJob(job)
        queue.async { job.runSynchronously(on: self.asUnownedTaskExecutor()) }
    }
}
