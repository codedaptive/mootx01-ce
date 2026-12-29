// FederationStateActor+CloudKitSideSchemaAttach.swift
//
// The uncached CKSideSchema ledger read and attach behind the parked-outbox purge.

import ConvergenceKit
import PersistenceKit

extension FederationStateActor {
    /// The attach decision for a tombstone whose enable has ended: the same
    /// ledger read and attach against `storage`, with no cache. It does not
    /// log a refusal; the current enable's own decision logs its storage's.
    static func attachCloudKitSideSchemaUncached(storage: any Storage) async throws -> Bool {
        let ledgerVersion = try await readCloudKitLedgerVersion(storage: storage)
        guard ledgerVersion == CKSideSchema.declaration.version else { return false }
        return try await openCloudKitSideSchema(storage: storage) == .attached
    }

    /// The CloudKit ledger version on `storage`; a failed read is a
    /// `transportFailure`.
    static func readCloudKitLedgerVersion(storage: any Storage) async throws -> Int {
        let kitID = CKSideSchema.declaration.kitID
        return try await InboundApplyRead.run(table: "schema ledger \(kitID)") {
            try await storage.currentSchemaVersion(for: kitID)
        }
    }

    static func openCloudKitSideSchema(storage: any Storage) async throws -> CloudKitOutboxAttachOutcome {
        do {
            try await storage.openExisting(schema: CKSideSchema.declaration)
        } catch {
            let context = "read \(CKSideSchema.outboxTable)"
            if let refusal = SyncError.schemaUpgradeRefusal(error, context: context) { throw refusal }
            switch error {
            case StorageError.constraintViolation, StorageError.featureGated:
                return .cannotAttach
            default:
                throw SyncError.transportFailure(detail: "\(context): \(error)")
            }
        }
        return .attached
    }
}
