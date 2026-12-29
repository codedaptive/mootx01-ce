// CloudKitSyncEngine+ZoneSubscription.swift
//
// CloudKitSyncEngine's public zone-subscription surface; the host-app contract
// is in ZoneSubscription.swift.

// MARK: - CloudKitSyncEngine public surface

extension CloudKitSyncEngine {

    /// Register a silent-push `CKRecordZoneSubscription` for this engine's zone.
    ///
    /// Call after `enable()` succeeds. Idempotent: repeated calls save the
    /// same subscription ID — safe to call on every app launch.
    ///
    /// **Host app responsibilities before calling:**
    /// 1. Declare the `com.apple.developer.icloud-services` → CloudKit entitlement.
    /// 2. Register for remote notifications (UIApplication.registerForRemoteNotifications()
    ///    or equivalent). The kit does not call UIApplication/NSApplication.
    /// 3. Forward notification payloads via `handleRemoteNotification(userInfo:)`.
    ///
    /// **Degradation guarantee:** if the subscription is never registered,
    /// or if APNs delivery is delayed or dropped, polling continues unchanged.
    /// All correctness guarantees of the engine rely solely on polling (B-11).
    public func registerZoneSubscription() async throws {
        try await stateActor.registerZoneSubscription()
    }

    /// Remove the zone subscription for this engine's zone.
    ///
    /// Safe to call even if no subscription is currently registered.
    /// After this returns, no further silent-push notifications will arrive
    /// for this zone until `registerZoneSubscription()` is called again.
    public func deregisterZoneSubscription() async throws {
        try await stateActor.deregisterZoneSubscription()
    }
}
