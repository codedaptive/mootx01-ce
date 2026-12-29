import Foundation

/// The twelve arbiter states.
public enum ProviderArbiterState: Sendable, Equatable {
    case absent
    case standaloneRegistered
    case bundledAwaitingApproval
    case bundledRegistered
    case ready(providerKind: ProviderKind, instance: UUID, estate: UUID, version: String)
    /// Both mechanisms registered; exactly one authenticated compatible owner
    /// holds the lock. Continue using it; offer cleanup; never start the other.
    case duplicateRegistration(winner: ProviderKind, instance: UUID)
    case handoverPreparing
    case handoverLeaseIssued
    case handoverStarting
    /// A live authenticated provider exists but the contract is incompatible.
    case incompatible(ContractCompatibility)
    case conflicted(ConflictReason)
    case recoveryRequired

    /// The stable wire encoding of the state (self-report surface). The
    /// twelve spellings are frozen: both shells must emit identical
    /// encodings, and the UI keys its honest states off them.
    public var wireEncoding: String {
        switch self {
        case .absent: return "absent"
        case .standaloneRegistered: return "standalone-registered"
        case .bundledAwaitingApproval: return "bundled-awaiting-approval"
        case .bundledRegistered: return "bundled-registered"
        case .ready: return "ready"
        case .duplicateRegistration: return "duplicate-registration"
        case .handoverPreparing: return "handover-preparing"
        case .handoverLeaseIssued: return "handover-lease-issued"
        case .handoverStarting: return "handover-starting"
        case .incompatible: return "incompatible"
        case .conflicted: return "conflicted"
        case .recoveryRequired: return "recovery-required"
        }
    }

    /// Every wire encoding, in fixed order — part of the canonical
    /// self-report, so a shell whose arbiter diverges has a different module
    /// digest.
    public static let allWireEncodings: [String] = [
        "absent", "standalone-registered", "bundled-awaiting-approval",
        "bundled-registered", "ready", "duplicate-registration",
        "handover-preparing", "handover-lease-issued", "handover-starting",
        "incompatible", "conflicted", "recovery-required",
    ]
}
