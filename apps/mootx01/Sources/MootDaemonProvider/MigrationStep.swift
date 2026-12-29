/// The migration machine's steps, in order. These are OBSERVABILITY states
/// (self-report + UI vocabulary) — deliberately NOT arbiter states: the
/// twelve `ProviderArbiterState` wire encodings are frozen, and
/// `awaiting-migration-grant` is a migration-machine fact, not a provider
/// arbitration fact.
public enum MigrationStep: Int, Sendable, Equatable, CaseIterable {
    /// Census assembled and judged.
    case census = 0
    /// Exactly one valid candidate elected by the census.
    case exactlyOneCandidate = 1
    /// The provider issued a challenge and awaits the attended grant.
    case awaitingMigrationGrant = 2
    /// The one-use grant was consumed (durably burnt).
    case grantConsumed = 3
    /// The source was exclusively opened, checkpointed, proven WAL-empty,
    /// identity-read, and closed.
    case sourceQuiesced = 4
    /// The closed main was copied into the incoming directory and the staged
    /// receipt is durable.
    case staged = 5
    /// The incoming copy verified (digest, read-only open, identity).
    case verified = 6
    /// The atomic rename into canonical completed and the receipt finalized.
    case committed = 7
    /// The target provider proved authenticated readiness for the same
    /// estate UUID.
    case targetReady = 8
    /// The receipt reached its terminal committed form AND the one-use grant
    /// material was removed with its absence verified. Reached only
    /// after `committed`; a machine that could not remove the material fails
    /// with `.grantMaterialRetained` rather than claiming this state.
    case receiptFinal = 9
    /// Failure path: the canonical copy was quarantined (renamed aside,
    /// never unlinked).
    case quarantined = 10
    /// Reserved: this migrator never produces this step.
    case rolledBack = 11
    /// Failure path: no compatible rollback; operator recovery required.
    case recoveryRequired = 12

    /// The stable wire encoding. Prefixed so no spelling can collide with an
    /// arbiter state (the frozen 12).
    public var wireEncoding: String {
        switch self {
        case .census: return "migration-census"
        case .exactlyOneCandidate: return "migration-one-candidate"
        case .awaitingMigrationGrant: return "awaiting-migration-grant"
        case .grantConsumed: return "migration-grant-consumed"
        case .sourceQuiesced: return "migration-source-quiesced"
        case .staged: return "migration-staged"
        case .verified: return "migration-verified"
        case .committed: return "migration-committed"
        case .targetReady: return "migration-target-ready"
        case .receiptFinal: return "migration-receipt-final"
        case .quarantined: return "migration-quarantined"
        case .rolledBack: return "migration-rolled-back"
        case .recoveryRequired: return "migration-recovery-required"
        }
    }

    /// Every wire encoding, in step order — part of the self-report digest.
    public static let allWireEncodings: [String] = MigrationStep.allCases.map { $0.wireEncoding }
}
