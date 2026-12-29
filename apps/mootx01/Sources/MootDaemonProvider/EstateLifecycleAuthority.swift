// MARK: - Injected authority seams
//
// The provider substrate NEVER constructs a production estate, installer,
// process supervisor, or Keychain path on its own. Every side-effectful
// capability arrives through an injected authority protocol (this one,
// InstallerAuthority, ProcessExitAuthority, SourceAuthenticationAuthority,
// SessionRevocationAuthority, BindAuthority and KeychainItemAuthority, and the
// census/grant/migration seams SourceEstateAccess, KeyEscrowAuthority,
// FileMigrationAuthority and MigrationReceiptPersisting), injected at
// construction. The SQLite-semantic seams have NO production conformer in
// this module by design: the estate stack sits above this package's frozen
// dependency graph. Production conformers that do live here (for example
// DataProtectionKeychainAuthority and SecureFileMigration) are not SQLite
// seams; the test target and the proof shell inject fakes. This is the
// production-darkness boundary expressed as a type-system fact rather than a
// convention.

// MARK: - Injected authorities (no production estate conformer in this module)

/// Estate lifecycle operations, injected. This module has NO production
/// implementation of this protocol — the estate stack sits above this
/// package's frozen dependency graph. Tests inject adversarial counting fakes.
public protocol EstateLifecycleAuthority: Sendable {
    /// Refuse new writes. Handover step 3 begins here.
    func stopWrites() async throws
    /// Drain in-flight work after writes stop.
    func drain() async throws
    /// Checkpoint the WAL after draining.
    func checkpoint() async throws
    /// Close the estate after checkpointing.
    func closeEstate() async throws
    /// Open the SAME estate on the target side (handover step 6) or at
    /// provider activation, returning proof of identity and schema.
    func openEstate() async throws -> EstateReadyProof
}
