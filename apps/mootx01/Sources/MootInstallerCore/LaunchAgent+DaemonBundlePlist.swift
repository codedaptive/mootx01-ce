// LaunchAgent+DaemonBundlePlist.swift
//
// The disabled and enabled daemon-bundle plists and the provider log names.

import Foundation

extension LaunchAgent {
    /// The provider bundle's launchd stdout log filename. The provider
    /// prints its one-line exit report to stdout, so this file is where
    /// `ProviderLastExit` reads why a registered provider is not hosting.
    public static let providerStdoutLogName = "mootx01-provider.out.log"
    /// The provider bundle's launchd stderr log filename.
    public static let providerStderrLogName = "mootx01-provider.err.log"

    /// The DISABLED-install bundle-form daemon plist: ProgramArguments point
    /// INSIDE the bundle's `Contents/MacOS` (never a raw binary with
    /// "serve"), `RunAtLoad` and `KeepAlive` are false, and the label is the
    /// bundle's own (`DaemonBundle.launchAgentLabel`) so the legacy
    /// raw-serve registration is retained untouched until authenticated
    /// readiness. Pure — unit-testable without launchd.
    public static func makeDaemonBundlePlist(homeDirectory: URL) -> String {
        let logsDir = MootPaths.logsDirURL(homeDirectory: homeDirectory)
        return makePlist(
            label: DaemonBundle.launchAgentLabel,
            programArguments: DaemonBundle.programArguments(homeDirectory: homeDirectory),
            stdoutPath: logsDir.appendingPathComponent(providerStdoutLogName).path,
            stderrPath: logsDir.appendingPathComponent(providerStderrLogName).path,
            runAtLoad: false,
            keepAlive: false
        )
    }

    // MARK: - ENABLED bundle plist

    /// The ENABLED bundle-form daemon plist: identical to the disabled variant
    /// except `RunAtLoad` and `KeepAlive` are both true, so launchd starts
    /// the provider at login and restarts it on any exit (documented
    /// restart policy).
    ///
    /// The installer writes this variant (resident mode is live via
    /// `CommunityResidentMain.run`). The DISABLED path (`makeDaemonBundlePlist` /
    /// `installDaemonBundleDisabled`) is kept for rollback and audit.
    ///
    /// Pure — unit-testable without launchd.
    public static func makeDaemonBundlePlistEnabled(homeDirectory: URL) -> String {
        let logsDir = MootPaths.logsDirURL(homeDirectory: homeDirectory)
        return makePlist(
            label: DaemonBundle.launchAgentLabel,
            programArguments: DaemonBundle.programArguments(homeDirectory: homeDirectory),
            stdoutPath: logsDir.appendingPathComponent(providerStdoutLogName).path,
            stderrPath: logsDir.appendingPathComponent(providerStderrLogName).path,
            runAtLoad: true,   // ENABLED: start at login
            keepAlive: true    // ENABLED: restart on any exit
        )
    }
}
