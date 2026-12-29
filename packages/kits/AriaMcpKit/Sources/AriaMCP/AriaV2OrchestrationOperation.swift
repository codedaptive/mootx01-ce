// AriaV2OrchestrationOperation.swift — the four orchestration operations.

import AriaMCPWire
import Foundation

/// The four small selected-v2 orchestration operations.  This is deliberately
/// unregistered: the selected catalog and transport own admission and wiring.
/// Its lower seam carries typed values, never a v1 runner result or rendered
/// text that would need parsing.
public enum AriaV2OrchestrationOperation: String, Sendable, Equatable {
    case synthesize = "moot_synthesize"
    case runMigration = "moot_migration_run"
    case confirmMigration = "moot_migration_confirm"
    case federatedSearch = "moot_federated_recall"

    /// `moot_migration_run` retains candidate branches for a later
    /// confirmation, so it is a write, as the mutation inventory lists it.
    var effect: AriaV2OperationEffect {
        switch self {
        case .runMigration, .confirmMigration: return .write
        default: return .read
        }
    }
}
