// OwnershipProbeOutcome.swift
// MootInstallerCore: the live-owner probe's result.
// Trust-boundary overview: ProviderOwnershipProbe.swift.

import Foundation
import MootDaemonProvider
import ServingLib

/// The result of the authenticated live-owner detection probe.
///
/// Returned by `ProviderOwnershipProbe.detect(homeDirectory:)`.  The probe is
/// fail-closed: any subprocess failure, JSON parse error, or unknown outcome
/// maps to `.absent` or `.unauthenticated`, never to a false `.healthy`.
public enum OwnershipProbeOutcome: Sendable, Equatable {

    /// An authenticated, schema-3 MAC-verified, version-compatible bundled
    /// owner was detected.  `kind` is the running provider artifact kind;
    /// `preferredKind` is the durable preference (nil when no preference record
    /// has been written yet).
    case healthy(kind: ProviderKind, preferredKind: ProviderKind?)

    /// No authenticated owner is detectable.  Causes:
    /// - Bundle executable is absent (binary not installed)
    /// - Shell mode unrecognised (old bundle without owner-status support) —
    ///   explicitly "mode absent", NOT "authentication failed"
    /// - K_install was never minted (provider never activated)
    /// - Descriptor file does not exist
    ///
    /// Normal install / upgrade proceeds when this is returned.
    case absent

    /// An authenticated owner exists but is version-incompatible with this CLI.
    /// `verdict` is the verbatim `VersionCompatibilityVerdict` —
    /// surface it to the user unchanged for directed update messaging.
    /// This case NEVER authorises starting a second provider.
    case incompatible(verdict: VersionCompatibilityVerdict)

    /// A descriptor or process is present but cannot be authenticated.
    /// Causes:
    /// - The bundle executable is present but fails static code-signature
    ///   verification (unsigned, ad-hoc, or wrong bundle identifier) — this
    ///   is the F1 trust-boundary guard: a planted impostor binary is refused
    ///   here before it is ever launched.
    /// - Wrong MAC, schema-2 legacy descriptor, or Keychain fatal error (as
    ///   reported by the subprocess after successful signature verification).
    ///
    /// NEVER kills or replaces the running process — only blocks automated
    /// client-only install.
    case unauthenticated
}
