// DaemonBundle.swift
//
// The SINGLE constant surface for the daemon-bundle artifact. Every spelling
// of the bundle's name, executable, label, plist location, and LaunchAgent
// ProgramArguments comes from here; the Makefile, build-pkg.sh, and
// release.yml text artifacts are verified against these constants by a
// parity test (LaunchAgentTests §Distribution parity; release.yml in
// DistributionReleaseParityTests), so generated and manual sources cannot
// diverge.

import Foundation
import MootProductIdentity

/// Constants and path math for the signed app-like daemon provider bundle
/// (the packaged form of the `mootx01-daemon` thin shell over
/// MootDaemonProvider). Pure path math — no filesystem touching.
public enum DaemonBundle {

    /// The bundle's on-disk name. The pkg payload, the Makefile recipe, and
    /// release.yml all stage exactly this name.
    public static let bundleName = "Mootx01DaemonProvider.app"

    /// The executable inside `Contents/MacOS`.
    public static let executableName = "Mootx01DaemonProvider"

    /// The bundle identifier of the direct-install daemon provider bundle.
    /// Distinct from the SANDBOXED nested helper
    /// (`com.codedaptive.mootx01.macos.daemonproviderhelper` in project.yml)
    /// — same provider module, different packaging and registration channel.
    public static let bundleIdentifier = MootProductIdentity.Apple.BundleIdentifiers.daemonProvider

    /// The LaunchAgent label for the BUNDLE-form daemon registration.
    /// Deliberately NOT `MootPaths.daemonLabel` (`com.mootx01.daemon`, the
    /// legacy raw-serve plist): the legacy artifact is retained — plist,
    /// label, and running job untouched — until the bundle provider proves
    /// authenticated readiness, so the two registrations coexist
    /// under the arbiter rather than replacing each other blindly.
    public static let launchAgentLabel = MootProductIdentity.Services.daemonProviderLaunchAgentLabel

    /// The shell mode the LaunchAgent invokes. The mode fail-closes honestly
    /// (exit 4) while estate hosting is not active. The arguments are the final
    /// contract, so an upgrade never has to rewrite the plist.
    public static let residentModeArgument = "resident"

    /// The installed bundle location:
    /// `<home>/.mootx01/bin/Mootx01DaemonProvider.app`. It lives inside the
    /// `bin/` payload tree deliberately: the pkg postinstall relocates the
    /// staged `bin/` directory wholesale, so the bundle rides the SAME
    /// validated placement path as the CLI binaries — one relocation
    /// contract, no second placement rule.
    public static func installedBundleURL(homeDirectory: URL) -> URL {
        MootPaths.installedBinaryDirURL(homeDirectory: homeDirectory)
            .appendingPathComponent(bundleName, isDirectory: true)
    }

    /// The bundle's executable: `.../Contents/MacOS/Mootx01DaemonProvider`.
    /// This is the path the LaunchAgent ProgramArguments carry — always
    /// inside the bundle, never a raw binary.
    public static func bundleExecutableURL(homeDirectory: URL) -> URL {
        installedBundleURL(homeDirectory: homeDirectory)
            .appendingPathComponent("Contents", isDirectory: true)
            .appendingPathComponent("MacOS", isDirectory: true)
            .appendingPathComponent(executableName, isDirectory: false)
    }

    /// The bundle-form LaunchAgent plist location.
    public static func launchAgentPlistURL(homeDirectory: URL) -> URL {
        homeDirectory
            .appendingPathComponent("Library", isDirectory: true)
            .appendingPathComponent("LaunchAgents", isDirectory: true)
            .appendingPathComponent("\(launchAgentLabel).plist", isDirectory: false)
    }

    /// The exact ProgramArguments the bundle plist carries.
    public static func programArguments(homeDirectory: URL) -> [String] {
        [bundleExecutableURL(homeDirectory: homeDirectory).path, residentModeArgument]
    }

    /// Every artifact the daemon-bundle installation OWNS — the only things
    /// uninstall may remove. Estate databases, migration receipts, backups,
    /// key material, and every census candidate are NOT here and are NEVER
    /// touched by uninstall (explicit
    /// Delete All Data has its own separate, estate-owned flow and even that
    /// never touches non-owned census candidates).
    public static func ownedArtifactPaths(homeDirectory: URL) -> [String] {
        [
            installedBundleURL(homeDirectory: homeDirectory).path,
            launchAgentPlistURL(homeDirectory: homeDirectory).path,
        ]
    }
}
