// ManagerLaneLoopFlags.swift
//
// The flags the listener and its accept loop share.

import Synchronization

/// What the accept loop and its listener tell each other.
final class ManagerLaneLoopFlags: Sendable {
    /// Raised by `stop()` before it wakes the accept loop; read before each accept.
    let stopRaised = Atomic<Bool>(false)
    /// Set by the accept thread when the loop ended because the listener failed.
    let listenerFailed = Atomic<Bool>(false)
}
