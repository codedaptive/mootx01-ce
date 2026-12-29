import Foundation

extension DefaultEstateMigrator {

    // MARK: Resume

    func resumeFromStaged(_ receipt: MigrationReceipt) async throws -> MigrationOutcome {
        if FileManager.default.fileExists(atPath: transaction.canonicalURL.path) {
            // staged + canonical: the crash landed between rename and
            // finalize. Verify the canonical IS the staged copy, then
            // finalize — never re-copy over it.
            step = .verified
            let canonicalDigest = try await files.digestOf(url: transaction.canonicalURL)
            guard canonicalDigest == receipt.destinationDigestHex else {
                throw DaemonProviderError.migrationFault(.digestMismatch)
            }
            let identity = try await source.verifyReadOnlyOpen(destination: transaction.canonicalURL)
            guard identity.estateIdentifier == receipt.estateIdentifier else {
                throw DaemonProviderError.migrationFault(.identityMismatch)
            }
            step = .committed
            var committed = receipt
            committed.state = .committed
            committed.finalizedAt = clock()
            try receipts.write(committed.sealed(installationRoot: installationRoot), lockProof: lockProof)
            try removeGrantMaterial()
            step = .receiptFinal
            return .committed
        }
        // staged + no canonical: the crash landed before the rename. The
        // source is retained and closed; re-run the whole pipeline (safe
        // retry — every step is idempotent against the retained source).
        return try await freshRun()
    }
}
