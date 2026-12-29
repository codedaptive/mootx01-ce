// LANAcceptStopFlag.swift
// The LAN accept loop's stop flag, shared between stop() and the accept thread.

import Synchronization

// MARK: - Accept-thread control

/// The accept loop's stop flag, shared between `stop()` and the accept thread.
///
/// `Atomic` is noncopyable, so it lives in a class rather than in the
/// `ServingState` payload, which must stay copyable.
final class LANAcceptStopFlag: Sendable {
    /// Set by `stop()` before it writes to the wake pipe; read by the loop before
    /// each accept attempt.
    let raised = Atomic<Bool>(false)
}
