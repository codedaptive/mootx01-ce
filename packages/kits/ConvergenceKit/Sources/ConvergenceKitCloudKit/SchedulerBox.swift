// SchedulerBox.swift
//
// The actor CloudKitSyncEngine holds its active AdaptivePollScheduler behind.

/// Actor that safely holds a nullable AdaptivePollScheduler.
///
/// CloudKitSyncEngine is `Sendable` and `final class`, so all stored properties
/// must be `Sendable` or protected by a synchronization mechanism. Using an actor
/// here satisfies both: actors are unconditionally `Sendable`, and property
/// mutations are serialised through actor isolation.
actor SchedulerBox {
    private var scheduler: AdaptivePollScheduler?
    func set(_ s: AdaptivePollScheduler?) { scheduler = s }
    func get() -> AdaptivePollScheduler?  { scheduler }
}
