import AriaMCPWire
import Foundation
import EideticLib
import GeniusLocusKit
import LatticeLib
import LocusKit
import PersistenceKit
import VaultKit

/// Direct lower bindings that are already public, typed production APIs.
/// Admission remains owned by the selected surface; this type deliberately
/// does not call the v1 dispatcher or interpret one of its rendered results.
public enum AriaV2DataMobilityLower {
    public static let supported: Set<String> = [
        "moot_reindex", "moot_reclassify_fdc", "moot_palace_import", "moot_json_import",
        "moot_file_dataset", "moot_dataset_query", "moot_dataset_stats",
        "moot_vault_status", "moot_vault_reconcile",
    ]

    public enum Failure: Error, Sendable {
        case refusal(AriaV2OperationalRefusal)
    }

    static func unavailable(_ tool: String) -> Failure {
        .refusal(.init(
            code: "mobility_lower_unavailable",
            message: "\(tool) has no typed production lower authority for the selected estate.",
            retryable: false
        ))
    }

    /// The refusal a storage failure of this class surfaces with, or nil for a
    /// class that stays the opaque `mobility_unavailable`. Write contention
    /// and an exhausted pool give `storage_busy` (retryable); an unavailable
    /// backend gives `storage_unavailable` (not retryable). Each message is
    /// fixed text for its class. A missing row, a duplicate key or a
    /// malformed query would tell the caller what the estate holds, so those
    /// are never surfaced.
    static func storageRefusal(_ storageClass: StorageErrorClass) -> AriaV2OperationalRefusal? {
        switch storageClass {
        case .transactionConflict, .poolExhausted:
            return .init(code: "storage_busy", message: "The estate's storage is busy.", retryable: true)
        case .backendUnavailable:
            return .init(code: "storage_unavailable", message: "The estate's storage is unavailable.", retryable: false)
        default:
            return nil
        }
    }
}
