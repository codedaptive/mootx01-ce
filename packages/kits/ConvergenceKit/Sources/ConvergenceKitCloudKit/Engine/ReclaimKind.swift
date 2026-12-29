// ReclaimKind.swift
//
// The variant within CKErrorClass's `reclaim` posture.

/// Variant within the `reclaim` posture.
public enum ReclaimKind: Equatable, Sendable {
    /// The CloudKit zone was deleted (zoneNotFound) or the user deleted it
    /// (userDeletedZone). The zone must be re-created before re-pushing.
    case zoneNotFound

    /// The server change token was invalidated (zone history truncated or token
    /// too old). PullCycle clears the persisted token and re-pulls from scratch
    /// on this error. On the push path the kind is raised, and PushCycle logs it.
    case changeTokenExpired
}
