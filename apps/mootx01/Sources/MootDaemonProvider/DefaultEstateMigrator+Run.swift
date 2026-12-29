import Foundation

extension DefaultEstateMigrator {

    /// Run the migration to completion, resuming idempotently from any
    /// durable crash point:
    ///
    ///   committed receipt      → `.alreadyCommitted`, zero side effects.
    ///   staged + canonical     → verify-and-finalize.
    ///   staged + no canonical  → safe retry from quiescence (source retained).
    ///   no receipt             → fresh run.
    ///
    /// - Throws: `DaemonProviderError` on any refusal; the source and backup
    ///   are retained on EVERY failure path.
    public func run() async throws -> MigrationOutcome {
        // Hold-then-verify: the worker HOLDS the lock; a stale proof refuses
        // before any side effect.
        try lockProof.validate()

        if let existing = try receipts.load() {
            // A receipt this transaction did not write, or one that fails
            // its MAC, is not ours to act on.
            guard existing.verifyMAC(installationRoot: installationRoot) else {
                throw DaemonProviderError.migrationFault(.receiptUnreadable)
            }
            guard existing.transactionIdentifier == transaction.transactionIdentifier else {
                throw DaemonProviderError.migrationFault(.receiptMismatch)
            }
            switch existing.state {
            case .committed:
                // Idempotent tail: a committed receipt whose grant material
                // still exists (crash between finalize and removal) gets the
                // removal completed here rather than left behind.
                try removeGrantMaterial()
                step = .receiptFinal
                return .alreadyCommitted
            case .staged:
                return try await resumeFromStaged(existing)
            case .quarantined, .rolledBack, .recoveryRequired:
                // Terminal failure states require operator action — a re-run
                // must not silently restart them.
                throw DaemonProviderError.migrationFault(.sequenceViolation)
            }
        }
        return try await freshRun()
    }

    /// Run, converting a migration FAULT into its terminal disposition:
    /// quarantine a canonical this run created (rename aside, never unlink),
    /// durably record the disposition, remove the burnt grant material, and
    /// return the disposition. The source is never touched on any path.
    ///
    /// This is the recovery entry point a supervisor calls when it wants the
    /// disposition rather than the fault. A run that SUCCEEDS here is a
    /// caller-sequencing error — the caller asked for failure handling on a
    /// machine that had nothing to fail — and refuses with
    /// `.sequenceViolation`; callers that may succeed use `run`.
    ///
    /// NOTE: this migrator never produces `.rolledBack`. Every non-quarantinable
    /// failure lands in
    /// `.recoveryRequired`, which retains the source and the backup and asks
    /// for an operator. A rollback across an unsupported schema/auth
    /// downgrade is the one outcome worse than a stalled migration, so
    /// synthesizing one here would be the wrong kind of completeness.
    public func runExpectingFailure() async throws -> MigrationFailureDisposition {
        do {
            _ = try await run()
            // Nothing failed: the caller's expectation, not the machine, is
            // out of sequence.
            throw DaemonProviderError.migrationFault(.sequenceViolation)
        } catch let error as DaemonProviderError {
            guard case .migrationFault = error else { throw error }
            // Quarantine only what THIS machine created: a canonical that
            // exists while our receipt is staged is our unverified copy.
            let canonicalExists = FileManager.default.fileExists(atPath: transaction.canonicalURL.path)
            let staged = try? receipts.load()
            if canonicalExists, staged?.state == .staged {
                try await files.quarantineCanonical(
                    canonical: transaction.canonicalURL,
                    quarantineDirectory: transaction.quarantineDirectory
                )
                if var receipt = staged {
                    receipt.state = .quarantined
                    try receipts.write(receipt.sealed(installationRoot: installationRoot), lockProof: lockProof)
                }
                // Terminal abort: the burnt grant's material goes too.
                try removeGrantMaterial()
                step = .quarantined
                return .quarantined
            }
            if var receipt = staged, receipt.state == .staged {
                receipt.state = .recoveryRequired
                try receipts.write(receipt.sealed(installationRoot: installationRoot), lockProof: lockProof)
            }
            // Terminal abort: the burnt grant's material goes too.
            try removeGrantMaterial()
            step = .recoveryRequired
            return .recoveryRequired
        }
    }
}
