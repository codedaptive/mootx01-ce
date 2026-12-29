// DiscoveryVisibilityPolicy.swift — ConvergenceKitFederation
//
// UserDefaults persistence for the LAN discoverability setting.

import Foundation

/// UserDefaults persistence for `DiscoveryVisibility`.
///
/// Pattern mirrors `SyncPolicy`: pure-function enum with a
/// `defaultsKey` constant and a typed reader/writer, testable with a custom
/// `UserDefaults` suite.
public enum DiscoveryVisibilityPolicy {
    /// UserDefaults key for the federation discovery visibility setting.
    /// Bind via `@AppStorage(DiscoveryVisibilityPolicy.defaultsKey)` in SwiftUI.
    public static let defaultsKey = "federationDiscoveryVisibility"

    /// Reads the current setting.
    ///
    /// Returns `.off` when the key is absent (first run). Off is the default —
    /// the user must affirmatively enable LAN discovery.
    ///
    /// - Parameter defaults: The `UserDefaults` suite to query.
    public static func visibility(defaults: UserDefaults = .standard) -> DiscoveryVisibility {
        let raw = defaults.integer(forKey: defaultsKey)
        return DiscoveryVisibility(rawValue: raw) ?? .off
    }

    /// Writes `visibility` to `defaults`.
    ///
    /// - Parameters:
    ///   - visibility: The new visibility setting.
    ///   - defaults: The `UserDefaults` suite to write to.
    public static func setVisibility(_ visibility: DiscoveryVisibility, defaults: UserDefaults = .standard) {
        defaults.set(visibility.rawValue, forKey: defaultsKey)
    }
}
