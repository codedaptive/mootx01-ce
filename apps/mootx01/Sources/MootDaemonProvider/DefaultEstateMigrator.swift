import Foundation

// MARK: - Closed-database migration to the canonical estate
//
// The migrator moves ONE quiesced, identity-verified legacy default estate
// into the canonical App Group location, under the held exclusive provider
// lock, with a durable MACed receipt whose ordering is the contract:
//
//   quiesce (exclusive open → checkpoint TRUNCATE → positive empty-WAL proof
//   → identity read → close) → immutable backup → copy closed main into the
//   transaction incoming directory (fsync file + directory) → verify (digest,
//   read-only open, integrity, identity) → DURABLE staged receipt (fsynced,
//   full identity set) → ATOMIC RENAME into canonical (fsync parent) →
//   receipt finalized committed.
//
// The staged receipt lands BEFORE the rename, so every crash point
// converges:
//   staged + no canonical      → safe retry (source retained, re-runnable)
//   staged + canonical verifies → verify-and-finalize
//   committed                  → idempotent no-op
// and at no point do two openable authorities exist for the same estate: the
// source is closed before any copy, and the copy is verified before it can
// become canonical.
//
// The source is NEVER deleted, mutated, or checkpoint-raced: the
// `FileMigrationAuthority` seam has no delete primitive at all (structural),
// `-shm` is never copied and a live `-wal` refuses upstream (census +
// empty-WAL proof), and every failure path retains the source and the backup.
//
// SQLite-semantic operations cross the injected `SourceEstateAccess` seam,
// which has NO production conformer in this module (frozen package graph).
// The machine, ordering, receipts, and crash convergence are proven here with
// adversarial fakes.

// MARK: - The migrator

/// The closed-database migrator. An actor: one migration at a time per
/// provider, always under the HELD exclusive lock (hold-then-verify —
/// `ProviderLockProof.validate` runs at entry and before every durable
/// write).
public actor DefaultEstateMigrator {

    let source: any SourceEstateAccess
    let files: any FileMigrationAuthority
    let receipts: any MigrationReceiptPersisting
    let lockProof: ProviderLockProof
    let installationRoot: [UInt8]
    let transaction: MigrationTransaction
    let clock: ProviderClock

    /// The machine's position, for observability (self-report / UI).
    public internal(set) var step: MigrationStep = .census

    public init(
        source: any SourceEstateAccess,
        files: any FileMigrationAuthority,
        receipts: any MigrationReceiptPersisting,
        lockProof: ProviderLockProof,
        installationRoot: [UInt8],
        transaction: MigrationTransaction,
        clock: @escaping ProviderClock
    ) {
        self.source = source
        self.files = files
        self.receipts = receipts
        self.lockProof = lockProof
        self.installationRoot = installationRoot
        self.transaction = transaction
        self.clock = clock
    }

    /// The incoming copy's location for this transaction.
    var incomingURL: URL {
        transaction.incomingDirectory
            .appendingPathComponent(transaction.transactionIdentifier.uuidString, isDirectory: true)
            .appendingPathComponent(transaction.canonicalURL.lastPathComponent, isDirectory: false)
    }
}
