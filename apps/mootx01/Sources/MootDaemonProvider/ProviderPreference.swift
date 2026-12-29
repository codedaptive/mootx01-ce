import Foundation
import AriaMCP
import ServingLib
import SubstrateKernel

// MARK: - Durable provider preference record
//
// The preference record answers one question: which provider kind does the
// user prefer for the next activation? It is written by the app (after
// attended viability check) or by the CLI installer (at bundle-preferred
// first install), and read by the arbiter at authority level 4 — BELOW every
// live lock claim, lease, and recovery state.
//
// Key design decisions (binding):
//
//   MAC domain:  "MOOTX01-PROVIDER-PREFERENCE-v1" — distinct from the
//     handover-lease domain ("MOOTX01-HANDOVER-LEASE-v1") and the migration-
//     grant domain ("MOOTX01-MIGRATION-GRANT-v1").  All three are HKDF
//     derivations from K_install; the preference and lease keys use zero salt
//     and the grant key salts with the challenge digest.  The domain string
//     IS the separator.
//
//   Zero-salt HKDF rationale:  the preference key must be
//     derivable independently by both the app and the daemon from K_install
//     alone — there is no per-write challenge to bind (contrast
//     MigrationGrantEnvelope.grantKey, which uses the challenge digest as salt
//     to bind to one outstanding challenge).  Zero salt is correct here.
//
//   File location:  `preferenceFile` lives in
//     `supportDirectory` BESIDE the descriptor — the same custody namespace
//     as `migrationGrantFile` and `migrationChallengeFile`.  It is NOT inside
//     `providerDirectory` (mode 0700, daemon-written).  The app is a
//     legitimate writer here; the daemon is a read-only consumer that validates
//     MAC + monotonic generation.
//
//   Fail-closed reads:  any unreadable, malformed, MAC-invalid, or
//     wrong-domain record is treated as NO preference — never a permissive
//     default and never a crash.
//
//   Monotonic generation enforcement:  a write of equal-or-lower
//     generation is refused.  A lower generation detected on disk is a
//     rollback and is refused on read.  Both checks are applied without
//     holding the provider lock — the preference sits below the lock in the
//     authority hierarchy.
//
//   Two legitimate writers:  the app records bundled-preferred after
//     attended viability; the CLI installer writes at bundle-preferred first
//     install.  The CLI does NOT rewrite simply because it ran later.

// MARK: - ProviderPreference record

/// The durable preference record.
///
/// Exactly five fields.  Deterministic: `now` is injected, never `Date()` inside.
public struct ProviderPreference: Sendable, Equatable {

    // The record holds exactly these five fields: no estate key, no installation root,
    // no bearer credential, no capability inventory, no migration bookmark.

    /// Which provider kind the issuer prefers for the next activation.
    public let preferredKind: ProviderKind

    /// Monotonic counter that increases with every preference write.  A
    /// reader that has seen generation N refuses any record with generation ≤ N
    /// as a rollback — the only valid successor is N+1 or higher.
    public let preferenceGeneration: UInt64

    /// The signing identity of the process that wrote this record (team +
    /// bundle + signing class).  Written at issue time so the daemon can verify
    /// that the writer is a known legitimate writer.
    public let issuingIdentity: SigningIdentityDescriptor

    /// Issue time as seconds since the Unix epoch, injected — never `Date()`
    /// inside this type (determinism mandate).
    public let issuedAt: UInt64

    /// The provider generation at the time of the last successfully completed
    /// handover, or zero if no handover has occurred.  Lets the arbiter detect
    /// a preference written before a subsequent handover completed.
    public let lastCompletedHandoverGeneration: UInt64

    /// HMAC-SHA256 over `macInput()` under the preference key.
    public var preferenceMAC: [UInt8]

    public init(
        preferredKind: ProviderKind,
        preferenceGeneration: UInt64,
        issuingIdentity: SigningIdentityDescriptor,
        issuedAt: UInt64,
        lastCompletedHandoverGeneration: UInt64,
        preferenceMAC: [UInt8]
    ) {
        self.preferredKind = preferredKind
        self.preferenceGeneration = preferenceGeneration
        self.issuingIdentity = issuingIdentity
        self.issuedAt = issuedAt
        self.lastCompletedHandoverGeneration = lastCompletedHandoverGeneration
        self.preferenceMAC = preferenceMAC
    }

    // MARK: Key derivation

    public static func preferenceKey(installationRoot: [UInt8]) -> [UInt8] {
        GrantHKDF.deriveKey(
            inputKeyMaterial: installationRoot,
            salt: [UInt8](repeating: 0, count: 32),
            info: Array(providerPreferenceDomain.utf8),
            outputByteCount: FirstPartyAuthProtocol.macByteCount
        )
    }
}
