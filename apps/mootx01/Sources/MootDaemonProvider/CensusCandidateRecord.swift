/// One candidate's census record — pure observation, no judgment.
public struct CensusCandidateRecord: Sendable, Equatable {

    /// The main database file's posture. Presence carries the identity facts
    /// the stale-resolution policy re-verifies against: size,
    /// device/inode, link count, and content digest.
    public enum Main: Sendable, Equatable {
        /// No main file at the candidate's derived location.
        case absent
        /// The main file with its identity facts.
        case present(bytes: UInt64, device: UInt64, inode: UInt64, linkCount: UInt64, digestSHA256Hex: String)
    }

    /// The candidate's `-wal` sibling posture. A NON-EMPTY WAL means the
    /// source is not quiesced; census never checkpoints, it reports.
    public enum WAL: Sendable, Equatable {
        /// No `-wal`, or an empty one — checkpointed.
        case absent
        /// A live WAL with content.
        case present(bytes: UInt64)
    }

    /// Which class this record observes.
    public let candidateClass: EstateCandidateClass
    /// Main-file posture.
    public let main: Main
    /// WAL posture.
    public let wal: WAL
    /// Encryption posture.
    public let encryption: EncryptionPosture
    /// Key reachability (without mint).
    public let keyReachability: KeyReachability
    /// The identity block, or `nil` when identity could not be verified —
    /// which classifies conservatively.
    public let identity: CensusIdentity?
    /// Receipt lineage coverage.
    public let receiptCoverage: ReceiptCoverage

    public init(
        candidateClass: EstateCandidateClass,
        main: Main,
        wal: WAL,
        encryption: EncryptionPosture,
        keyReachability: KeyReachability,
        identity: CensusIdentity?,
        receiptCoverage: ReceiptCoverage
    ) {
        self.candidateClass = candidateClass
        self.main = main
        self.wal = wal
        self.encryption = encryption
        self.keyReachability = keyReachability
        self.identity = identity
        self.receiptCoverage = receiptCoverage
    }

    /// Whether the main file exists at all.
    public var isNonEmpty: Bool {
        if case .present = main { return true }
        return false
    }
}
