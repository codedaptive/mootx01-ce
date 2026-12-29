// CoreAITimerExecutor.swift
//
// The executor that delivers `CoreAICallGate`'s overruns. A stuck Core AI call
// holds a Dispatch thread for good, and enough of them use up GCD's
// constrained thread limit, which the global queues and the gate's concurrent
// queue share; the cooperative pool may be busy too. A watchdog must need
// none of those threads, so its timer runs on a queue of its own.

import Dispatch

/// Runs the gate's timers on one serial Dispatch queue: the Dispatch timer's fire
/// (`CoreAICallBounds.dispatchSleep`), the timer task's resume and its
/// `finish(.overrun)` all run on `queue`, never on a cooperative-pool thread.
/// The queue is created with no target, so it targets the overcommit root queue
/// (libdispatch `_dispatch_lane_create_with_target`, queue.c: an unspecified
/// overcommit attribute is enabled for a serial queue, disabled for a concurrent
/// one), which starts a thread past the constrained limit.
final class CoreAITimerExecutor: TaskExecutor {
    static let shared = CoreAITimerExecutor()

    /// The serial queue every timer job runs on.
    let queue = DispatchQueue(label: "CorpusKit.CoreAICallTimer")

    private init() {}

    func enqueue(_ job: consuming ExecutorJob) {
        let job = UnownedJob(job)
        queue.async { job.runSynchronously(on: self.asUnownedTaskExecutor()) }
    }
}
