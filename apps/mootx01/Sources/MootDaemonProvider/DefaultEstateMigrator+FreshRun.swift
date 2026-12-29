import Foundation

extension DefaultEstateMigrator {

    // MARK: Fresh run

    func freshRun() async throws -> MigrationOutcome {
        // 1. Quiesce the source in the mandated order. Exclusive open →
        //    checkpoint(TRUNCATE) → POSITIVE empty-WAL proof → identity →
        //    close. Only the closed main file is ever copied; -wal is proven
        //    empty and -shm never travels.
        step = .sourceQuiesced
        try await source.openExclusive()
        try await source.checkpointTruncate()
        try await source.verifyEmptyWAL()
        let identity = try await source.readIdentity()
        try await source.close()

        // 2. Immutable recoverable backup, BEFORE anything else moves.
        try await files.preserveBackup(
            source: transaction.sourceURL, backupDirectory: transaction.backupDirectory
        )
        let backupDigest = try await files.digestOf(
            url: transaction.backupDirectory.appendingPathComponent(transaction.sourceURL.lastPathComponent)
        )

        // 3. Copy the closed main into the transaction incoming directory
        //    (fsynced file + directory inside the authority).
        let sourceDigest = try await files.copyMainToIncoming(
            source: transaction.sourceURL, incoming: incomingURL
        )

        // 4. Verify the copy: byte digest, then read-only open + integrity +
        //    identity through the SQLite seam.
        step = .verified
        let copyDigest = try await files.digestOf(url: incomingURL)
        guard copyDigest == sourceDigest else {
            throw DaemonProviderError.migrationFault(.digestMismatch)
        }
        let destinationIdentity = try await source.verifyReadOnlyOpen(destination: incomingURL)
        guard destinationIdentity == identity else {
            throw DaemonProviderError.migrationFault(.identityMismatch)
        }

        // 5. The DURABLE staged receipt lands BEFORE the rename, so
        //    a canonical estate can never exist without lineage.
        step = .staged
        try lockProof.validate()
        let staged = MigrationReceipt(
            transactionIdentifier: transaction.transactionIdentifier,
            state: .staged,
            sourceClass: transaction.sourceClass,
            sourceDigestHex: sourceDigest,
            destinationDigestHex: copyDigest,
            estateIdentifier: identity.estateIdentifier,
            schemaVersion: identity.schemaVersion,
            keyTransition: transaction.keyTransition,
            credentialGeneration: transaction.generations.credential,
            providerGeneration: transaction.generations.provider,
            descriptorGeneration: transaction.generations.descriptor,
            grantDigestHex: transaction.grantDigestHex,
            backupDigestHex: backupDigest,
            staleAccepted: transaction.staleAccepted,
            stagedAt: clock(),
            finalizedAt: 0,
            receiptMAC: []
        ).sealed(installationRoot: installationRoot)
        try receipts.write(staged, lockProof: lockProof)

        // 6. The atomic rename into canonical (+ parent fsync).
        try await files.atomicRenameIntoCanonical(
            incoming: incomingURL, canonical: transaction.canonicalURL
        )

        // 7. Finalize: committed.
        step = .committed
        var committed = staged
        committed.state = .committed
        committed.finalizedAt = clock()
        try receipts.write(committed.sealed(installationRoot: installationRoot), lockProof: lockProof)
        // 8. The one-use grant material is removed ONLY after the receipt is
        //    committed, and its absence is verified. Ordering
        //    matters: removing earlier would destroy the audit link before
        //    the lineage was durable.
        try removeGrantMaterial()
        step = .receiptFinal
        return .committed
    }
}
