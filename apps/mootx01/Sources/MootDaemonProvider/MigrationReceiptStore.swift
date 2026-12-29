import Foundation

/// The durable receipt store: atomic, fsynced writes under the lock; reads
/// through the full hygiene matrix, fail-closed.
public struct MigrationReceiptStore: MigrationReceiptPersisting, Sendable {

    private let fileURL: URL

    /// - Parameter fileURL: `ProviderRootLayout.migrationReceiptFile`.
    public init(fileURL: URL) {
        self.fileURL = fileURL
    }

    /// Load the durable receipt.
    ///
    /// - Returns: The receipt, or `nil` when GENUINELY absent.
    /// - Throws: `.migrationFault(.receiptUnreadable)` when present but
    ///   unreadable or undecodable — fail-closed: an unreadable receipt
    ///   refuses, it never resets a migration's history.
    public func load() throws -> MigrationReceipt? {
        let bytes: [UInt8]
        do {
            guard let fd = try SecureFiles.openValidatedIfExists(fileURL, flags: O_RDONLY) else {
                return nil
            }
            defer { close(fd) }
            bytes = try SecureFiles.readAll(fd: fd)
        } catch DaemonProviderError.hygieneViolation {
            throw DaemonProviderError.migrationFault(.receiptUnreadable)
        }
        guard let receipt = MigrationReceipt.decode(Data(bytes)) else {
            throw DaemonProviderError.migrationFault(.receiptUnreadable)
        }
        return receipt
    }

    /// Durably write `receipt` (atomic replace + fsync file and directory),
    /// serialized under the held provider lock.
    public func write(_ receipt: MigrationReceipt, lockProof: ProviderLockProof) throws {
        try lockProof.validate()
        let encoded = receipt.encoded()
        guard !encoded.isEmpty else {
            throw DaemonProviderError.migrationFault(.receiptUnreadable)
        }
        try SecureFiles.atomicReplace(encoded, at: fileURL)
    }
}
