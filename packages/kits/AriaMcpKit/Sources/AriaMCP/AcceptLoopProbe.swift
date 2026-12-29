// AcceptLoopProbe.swift

/// Test seam for the accept loop (internal; nil in production).
struct AcceptLoopProbe: Sendable {
    /// Runs on the accept thread at the top of every loop iteration, before
    /// anything on that iteration touches the listen fd; receives the listen fd.
    var beforeAccept: @Sendable (Int32) -> Void
    /// Runs on the cancelling side once its synchronous stop work is done,
    /// immediately before it waits for the accept thread to finish.
    var stopIssued: @Sendable () -> Void
}
