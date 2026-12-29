// LaunchAgent.swift
//
// Installs the moot-mgr resident host (the management & monitoring console)
// as a per-user launchd LaunchAgent so the loopback dashboard runs in the
// background, starts at login, and restarts if it exits. macOS-only: launchd
// is the platform's service manager, and moot-mgr is itself macOS-only
// (.macOS(.v26), GeniusLocusKit-backed).
//
// `makePlist` is pure (string in → string out) so the plist contract is
// unit-testable without touching launchd; the install/uninstall entry points
// shell out to /bin/launchctl and are compiled only on macOS.

import Foundation
import MootDaemonProvider

/// Manages the `com.mootx01.mgr` LaunchAgent: plist generation, load + start,
/// and teardown.
public enum LaunchAgent {

    /// Default loopback port the moot-mgr dashboard binds (ResidentHost.nPort).
    /// Surfaced here only to compose the user-facing dashboard URL; the
    /// resident host owns the authoritative default and may rebind if the
    /// MOOTX01_MGR_HTTP_PORT env override is set.
    public static let defaultDashboardPort: Int = 4200

    /// User-facing dashboard URL for the default port.
    public static var defaultDashboardURL: String {
        "http://127.0.0.1:\(defaultDashboardPort)"
    }
}
