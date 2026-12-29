// SecretSyncCloudKitTransportTokens.swift
//
// The closed SecretSync change-token vocabulary: the SecretSync zone names,
// and the rule that a token's presence carries no freshness meaning.

import ConvergenceKit

/// Closed SecretSync change-token vocabulary.
///
/// These cursors can resume transport after restart. Their presence, absence,
/// reset, and account membership carry no authorization or freshness meaning.
public enum SecretSyncCloudKitTransportTokens {
    public static let zoneNames = [
        SecretSyncCloudKitZones.controlZoneName,
        SecretSyncCloudKitZones.payloadZoneName,
    ]
    public static let presenceGrantsFreshness = false
}
