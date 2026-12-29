import Foundation

/// The identity set of one migration transaction, assembled by the caller
/// from the census election, the consumed grant, and the layout.
public struct MigrationTransaction: Sendable, Equatable {
    /// The transaction's identity (from injected randomness).
    public let transactionIdentifier: UUID
    /// The elected source candidate's class.
    public let sourceClass: EstateCandidateClass
    /// The source main file (provider-derived; verified against census by
    /// the grant-resolution policy before this transaction is built).
    public let sourceURL: URL
    /// The canonical destination.
    public let canonicalURL: URL
    /// The transaction incoming directory.
    public let incomingDirectory: URL
    /// The transaction quarantine directory.
    public let quarantineDirectory: URL
    /// The immutable backup directory.
    public let backupDirectory: URL
    /// SHA-256 hex of the consumed grant envelope.
    public let grantDigestHex: String
    /// Generations at staging.
    public let generations: ProviderGenerations
    /// Whether the grant's bookmark resolution was accepted stale.
    public let staleAccepted: Bool
    /// How the estate key transitioned — DERIVED by the caller from the
    /// consumed grant's escrow marker and the `EscrowRules` decision
    /// (`KeyTransition.derive`), never assumed by the migrator.
    public let keyTransition: KeyTransition
    /// The one-use grant envelope's location
    /// (`ProviderRootLayout.migrationGrantFile`), or `nil` when this
    /// transaction consumed no envelope (no sandboxed grant was required).
    /// The machine removes it after committed success or terminal abort and
    /// VERIFIES its absence.
    public let grantMaterialURL: URL?

    public init(
        transactionIdentifier: UUID, sourceClass: EstateCandidateClass,
        sourceURL: URL, canonicalURL: URL,
        incomingDirectory: URL, quarantineDirectory: URL, backupDirectory: URL,
        grantDigestHex: String, generations: ProviderGenerations, staleAccepted: Bool,
        keyTransition: KeyTransition, grantMaterialURL: URL? = nil
    ) {
        self.transactionIdentifier = transactionIdentifier
        self.sourceClass = sourceClass
        self.sourceURL = sourceURL
        self.canonicalURL = canonicalURL
        self.incomingDirectory = incomingDirectory
        self.quarantineDirectory = quarantineDirectory
        self.backupDirectory = backupDirectory
        self.grantDigestHex = grantDigestHex
        self.generations = generations
        self.staleAccepted = staleAccepted
        self.keyTransition = keyTransition
        self.grantMaterialURL = grantMaterialURL
    }
}
