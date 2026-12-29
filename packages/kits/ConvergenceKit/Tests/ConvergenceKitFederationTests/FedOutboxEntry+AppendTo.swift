// FedOutboxEntry+AppendTo.swift: appends a FedOutboxEntry through the storage overload, for the expunge fence tests.

@testable import ConvergenceKitFederation
import PersistenceKit

extension FedOutboxEntry {
    /// Appends this entry to `storage` through the storage overload of `FedOutboxStore.append`.
    func appendTo(_ storage: any Storage) async throws {
        try await FedOutboxStore.append(entry: self, to: storage, table: FederationSyncEngine.outboxTable)
    }
}
