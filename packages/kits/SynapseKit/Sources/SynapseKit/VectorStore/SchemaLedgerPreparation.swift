import MootProductIdentity
import OSLog
import PersistenceKit

// MARK: - Schema-ledger preparation (shared by VectorStore and VectorRepresentationClaims)

/// Moves a kit's schema-version ledger row from its former ids to its current
/// id through `Storage.renameSchemaKit(from:to:)` (PERSISTENCEKIT_SPEC I-7a).
/// One implementation for both SynapseKit ledger rows (`VectorStore` and
/// `VectorRepresentationClaims`) so the two never drift on what a conflict
/// means.
enum SchemaLedgerPreparation {

    /// Kit-level logger for the ledger preparation. The enum has no instance,
    /// so it cannot share `VectorStore`'s per-store logger; the category is
    /// the kit's, matching the other module-level loggers in SynapseKit.
    private static let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "SynapseKit")

    static func moveFormerRows(
        on storage: any Storage, from formerKitIDs: [String], to kitID: String
    ) async throws {
        for formerKitID in formerKitIDs {
            let outcome: SchemaKitRenameOutcome
            do {
                outcome = try await storage.renameSchemaKit(from: formerKitID, to: kitID)
            } catch {
                throw SynapseKitError.storeUnavailable(
                    "schema-version ledger rename \(formerKitID) → \(kitID) failed: \(error)")
            }
            switch outcome {
            case .renamed, .noRow:
                continue
            case let .conflict(oldVersion, newVersion):
                log.warning("schema-version ledger carries rows under both \(formerKitID, privacy: .public) (v\(oldVersion)) and \(kitID, privacy: .public) (v\(newVersion)); both left in place, migrating under \(kitID, privacy: .public)")
            }
        }
    }
}
