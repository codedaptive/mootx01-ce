// BundleCensusGate.swift
// MootInstallerCore: the census and plist-staging gate result.
// Trust-boundary overview: ProviderOwnershipProbe.swift.

import Foundation

/// The result of verifying the daemon bundle executable before a census exec
/// or a disabled-plist staging operation.
///
/// Both `InstallCommand` and `UpgradeCommand` call `BundleSignatureVerifier.gate(homeDirectory:)`
/// so the census and plist-write security boundary has ONE verification authority —
/// never two independent copies that could drift.
public enum BundleCensusGate: Sendable, Equatable {

    /// The bundle executable is absent or not executable at the expected path.
    ///
    /// This is the ordinary case when the release payload does not yet include
    /// the daemon provider bundle.  Callers should skip silently.
    case absent

    /// Bundle is present and its static code signature was verified.
    ///
    /// Census may proceed and the disabled plist may be staged.
    case verified

    /// Bundle is present but its static code signature could not be verified.
    ///
    /// Causes: unsigned, ad-hoc, wrong bundle identifier, or a Security-framework
    /// API error.  `userMessage` is a complete, printable warning line for CLI output.
    ///
    /// Census MUST NOT execute.  The disabled plist MUST NOT be staged — a
    /// disabled plist names the executable path in ProgramArguments and could be
    /// enabled by the same attacker who planted the impostor binary.
    case unverified(userMessage: String)
}
