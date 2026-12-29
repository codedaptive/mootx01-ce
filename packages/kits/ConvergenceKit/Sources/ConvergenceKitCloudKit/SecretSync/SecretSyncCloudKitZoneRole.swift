// SecretSyncCloudKitZoneRole.swift
//
// The closed set of SecretSync CloudKit zone roles.

/// Closed SecretSync CloudKit zone roles. Merely observing a zone or record is
/// never an authorization signal; authorization comes from validated policy.
public enum SecretSyncCloudKitZoneRole: CaseIterable, Sendable {
    case control
    case payload

    public var presenceGrantsAuthorization: Bool { false }
}
