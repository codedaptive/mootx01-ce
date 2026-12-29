import Foundation

/// The MACed, idempotent migration receipt (written `staged` BEFORE the atomic rename,
/// finalized `committed` after).
/// Carries digests and identifiers ONLY — never a path, key, or bookmark
/// byte; the grant participates as its digest.
public struct MigrationReceipt: Sendable, Equatable {

    /// The receipt MAC's HKDF domain. Distinct from every other domain.
    public static let receiptDomain = "MOOTX01-MIGRATION-RECEIPT-v1"

    /// Receipt lifecycle states.
    public enum State: String, Sendable, Equatable {
        /// Intent durable; the rename may or may not have happened yet.
        case staged
        /// The rename completed and verified.
        case committed
        /// The canonical copy was quarantined after a failure.
        case quarantined
        /// Reserved: this migrator never produces this state.
        case rolledBack = "rolled-back"
        /// Operator recovery required.
        case recoveryRequired = "recovery-required"
    }

    /// The migration transaction's identity.
    public let transactionIdentifier: UUID
    /// Lifecycle state.
    public var state: State
    /// The source candidate's class label (never its path).
    public let sourceClass: EstateCandidateClass
    /// SHA-256 hex of the closed source main file.
    public let sourceDigestHex: String
    /// SHA-256 hex of the verified destination copy.
    public let destinationDigestHex: String
    /// The estate's identity.
    public let estateIdentifier: UUID
    /// The estate's schema version.
    public let schemaVersion: UInt64
    /// How the key transitioned.
    public let keyTransition: KeyTransition
    /// Generations at staging.
    public let credentialGeneration: UInt64
    public let providerGeneration: UInt64
    public let descriptorGeneration: UInt64
    /// SHA-256 hex of the consumed grant envelope (bookmark NEVER appears).
    public let grantDigestHex: String
    /// SHA-256 hex of the immutable backup copy.
    public let backupDigestHex: String
    /// Whether a stale bookmark resolution was accepted — a
    /// FIRST-CLASS boolean, bound into the MAC; verification refuses a
    /// flag/receipt mismatch. Mutable only so adversarial tests can prove
    /// that flipping it breaks the MAC.
    public var staleAccepted: Bool
    /// Staging time, epoch seconds, injected clock.
    public let stagedAt: UInt64
    /// Finalization time (0 while staged).
    public var finalizedAt: UInt64
    /// HMAC-SHA256 over `macInput` under the receipt key.
    public var receiptMAC: [UInt8]

    public init(
        transactionIdentifier: UUID, state: State, sourceClass: EstateCandidateClass,
        sourceDigestHex: String, destinationDigestHex: String,
        estateIdentifier: UUID, schemaVersion: UInt64,
        keyTransition: KeyTransition,
        credentialGeneration: UInt64, providerGeneration: UInt64, descriptorGeneration: UInt64,
        grantDigestHex: String, backupDigestHex: String,
        staleAccepted: Bool, stagedAt: UInt64, finalizedAt: UInt64,
        receiptMAC: [UInt8]
    ) {
        self.transactionIdentifier = transactionIdentifier
        self.state = state
        self.sourceClass = sourceClass
        self.sourceDigestHex = sourceDigestHex
        self.destinationDigestHex = destinationDigestHex
        self.estateIdentifier = estateIdentifier
        self.schemaVersion = schemaVersion
        self.keyTransition = keyTransition
        self.credentialGeneration = credentialGeneration
        self.providerGeneration = providerGeneration
        self.descriptorGeneration = descriptorGeneration
        self.grantDigestHex = grantDigestHex
        self.backupDigestHex = backupDigestHex
        self.staleAccepted = staleAccepted
        self.stagedAt = stagedAt
        self.finalizedAt = finalizedAt
        self.receiptMAC = receiptMAC
    }
}
