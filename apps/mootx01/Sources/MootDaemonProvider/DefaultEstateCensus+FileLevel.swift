import Foundation

extension DefaultEstateCensus {

    /// Observe one candidate location at the FILE level (no identity tier):
    /// presence, size, device/inode/link posture, content digest, WAL
    /// posture, and encryption posture. Strictly read-only.
    ///
    /// - Parameters:
    ///   - candidateClass: The class label for the record.
    ///   - mainURL: The candidate's main database file location, derived by
    ///     the CALLER from its own container/known locations — never from
    ///     any envelope or foreign input (path is never authority).
    ///   - keyReachability: The caller's read-only key probe result.
    ///   - receiptCoverage: The caller's receipt-lineage answer.
    /// - Returns: The observed record, with `identity: nil` (the identity
    ///   tier requires the injected `SourceEstateAccess` seam).
    public static func observeFileLevel(
        candidateClass: EstateCandidateClass,
        mainURL: URL,
        keyReachability: KeyReachability,
        receiptCoverage: ReceiptCoverage
    ) -> CensusCandidateRecord {
        var status = stat()
        guard lstat(mainURL.path, &status) == 0, (status.st_mode & S_IFMT) == S_IFREG else {
            return CensusCandidateRecord(
                candidateClass: candidateClass, main: .absent, wal: .absent,
                encryption: .unreadable, keyReachability: keyReachability,
                identity: nil, receiptCoverage: receiptCoverage
            )
        }
        // Digest through a validated descriptor, STREAMED in fixed-size chunks:
        // a real estate is gigabytes, and `mootx01 install` runs this census on
        // real estates, so peak memory must be a constant. An unreadable
        // candidate is reported unreadable, never guessed at.
        let digestHex: String
        do {
            guard let fd = try SecureFiles.openValidatedIfExists(mainURL, flags: O_RDONLY) else {
                return CensusCandidateRecord(
                    candidateClass: candidateClass, main: .absent, wal: .absent,
                    encryption: .unreadable, keyReachability: keyReachability,
                    identity: nil, receiptCoverage: receiptCoverage
                )
            }
            defer { close(fd) }
            digestHex = try SecureFiles.streamingDigestHex(fd: fd)
        } catch {
            return CensusCandidateRecord(
                candidateClass: candidateClass,
                main: .present(
                    bytes: UInt64(status.st_size), device: UInt64(status.st_dev),
                    inode: UInt64(status.st_ino), linkCount: UInt64(status.st_nlink),
                    digestSHA256Hex: ""
                ),
                wal: .absent, encryption: .unreadable,
                keyReachability: keyReachability,
                identity: nil, receiptCoverage: receiptCoverage
            )
        }
        // WAL posture: an empty or absent -wal is "absent" (checkpointed);
        // -shm is deliberately ignored — it is never copied and never judged.
        let walURL = URL(fileURLWithPath: mainURL.path + "-wal")
        var walStatus = stat()
        let wal: CensusCandidateRecord.WAL
        if lstat(walURL.path, &walStatus) == 0, walStatus.st_size > 0 {
            wal = .present(bytes: UInt64(walStatus.st_size))
        } else {
            wal = .absent
        }
        return CensusCandidateRecord(
            candidateClass: candidateClass,
            main: .present(
                bytes: UInt64(status.st_size), device: UInt64(status.st_dev),
                inode: UInt64(status.st_ino), linkCount: UInt64(status.st_nlink),
                digestSHA256Hex: digestHex
            ),
            wal: wal,
            encryption: encryptionPosture(ofMainAt: mainURL, recorded: recordedEncryption(ofMainAt: mainURL)),
            keyReachability: keyReachability,
            identity: nil,
            receiptCoverage: receiptCoverage
        )
    }
}
