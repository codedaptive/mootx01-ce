import Foundation

// EstateLifetime.swift — how long a provisioned estate's identity and key
// material live (provisioning overview: EstateProvisionParams.swift).

// MARK: - EstateLifetime

/// Declares how long the estate's identity and encryption-key material should
/// live.
///
/// ## .durable (default)
///
/// The identity key (Ed25519 signing key) is written to the Apple Keychain and
/// survives process restarts. The whole-file database key (SQLCipher) is minted
/// by `EstateOpenPosture` and stored in the Keychain keyed to the estate file
/// path. This is the correct posture for user-owned estates that must survive
/// device restarts.
///
/// ## .ephemeral
///
/// The estate uses durable storage mechanics — a real SQLite file on disk, full
/// schema migration, SQLite persistence semantics — but with THROWAWAY identity
/// material. The identity key store is in-memory (`InMemoryEstateIdentityKeyStore`):
/// the Ed25519 signing key is generated at open time, lives only in process
/// memory, and leaves zero Keychain residue at process exit.
///
/// The whole-file database key, when used with an `.ephemeral` estate, must be
/// supplied by the caller WITHOUT minting a Keychain item — either as an
/// in-memory random key (for tests that care about SQLCipher semantics), or by
/// using `.plaintext` encryption (for tests that only care about persistence
/// without encryption overhead).
///
/// **Use case:** automated test loops and agent-driven test harnesses that need
/// to exercise SQLite persistence semantics without accumulating Keychain items.
/// Provision N ephemeral estates, run tests, tear down — zero keychain residue
/// by construction.
///
/// **Security note:** ephemeral-with-encryption works — an ephemeral estate can
/// still use a SQLCipher-encrypted file. The key simply lives in-memory and is
/// not recoverable after the process exits (the file becomes unreadable, which
/// is the correct posture for a throwaway test estate).
///
/// ## Declaration over inference
///
/// The choice of `.ephemeral` vs `.durable` is made explicitly by the caller at
/// provision time. GLK never infers ephemeral status from the storage backend or
/// from heuristics — declaration is the only mechanism.
public enum EstateLifetime: String, Sendable, Equatable, CaseIterable {
    /// Identity and db-key material are durable (Keychain-backed). Default.
    /// Correct for all user-owned production estates.
    case durable = "durable"
    /// Identity material lives only in process memory. SQLite storage mechanics
    /// are fully operational; the key store is in-memory. No Keychain writes at
    /// any point during the estate's life.
    case ephemeral = "ephemeral"
}
