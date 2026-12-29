// QueueCheckpointLease.swift
//
// The handle that heartbeats a checkpoint drain lease until it is released.

import Foundation
import Dispatch

public final class QueueCheckpointLease: @unchecked Sendable {
    private let timer: DispatchSourceTimer?
    private let stopped = DispatchSemaphore(value: 0)
    private let lock = NSLock()
    private var released = false
    init(_ lease: DrainLease?) {
        guard let lease else { timer = nil; return }
        let timer = DispatchSource.makeTimerSource(queue: DispatchQueue(label: "queue-checkpoint-lease"))
        self.timer = timer
        // SPEC I-8: monotonic read, not a wall-clock read (lease heartbeat timer).
        timer.schedule(deadline: .now() + DrainLease.heartbeatInterval,
                       repeating: DrainLease.heartbeatInterval)
        // SPEC I-8: sanctioned infrastructure clock read (lease liveness and heartbeat).
        timer.setEventHandler { lease.heartbeat(now: Date()) }
        let stopped = self.stopped
        timer.setCancelHandler { lease.release(); stopped.signal() }
        timer.resume()
    }
    public func release() {
        lock.lock()
        guard !released else { lock.unlock(); return }
        released = true
        lock.unlock()
        if let timer { timer.cancel(); stopped.wait() }
    }
    deinit { release() }
}
