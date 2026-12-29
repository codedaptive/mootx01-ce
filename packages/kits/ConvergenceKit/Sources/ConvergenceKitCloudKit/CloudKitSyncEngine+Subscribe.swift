// CloudKitSyncEngine+Subscribe.swift
//
// CloudKitSyncEngine's event stream: the SyncEngine witness subscribe() and
// its attach-guaranteed variant subscribeAttached().

import ConvergenceKit

extension CloudKitSyncEngine {

    public func subscribe() -> AsyncStream<SyncEvent> {
        let (stream, continuation) = AsyncStream<SyncEvent>.makeStream(bufferingPolicy: .bufferingOldest(256))
        let task = Task { await stateActor.attachSubscriber(continuation) }
        continuation.onTermination = { _ in task.cancel() }
        return stream
    }

    /// Attach-guaranteed variant of `subscribe()`.
    ///
    /// `subscribe()` attaches its continuation to the state actor via an
    /// unstructured Task, so an event emitted immediately after `subscribe()`
    /// returns can race the attachment and be missed. This variant awaits the
    /// attachment before returning, so every event emitted AFTER it returns is
    /// delivered. The protocol's `subscribe()` keeps its
    /// non-async shape (SPEC B-3 / INTERFACE); use this from tests and any
    /// caller that emits immediately after subscribing.
    public func subscribeAttached() async -> AsyncStream<SyncEvent> {
        let (stream, continuation) = AsyncStream<SyncEvent>.makeStream(bufferingPolicy: .bufferingOldest(256))
        await stateActor.attachSubscriber(continuation)
        return stream
    }
}
