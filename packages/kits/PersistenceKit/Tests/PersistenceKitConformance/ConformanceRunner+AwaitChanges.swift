// ConformanceRunner+AwaitChanges.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    /// Reads through a registry marker, including every real change before it.
    func awaitChanges(
        _ mailbox: ConformanceChangeMailbox, storage: any Storage, table: String
    ) async -> [TableChange] {
        guard let marker else {
            Issue.record("A conformance observer fixture requires a backend marker hook")
            return []
        }
        let key = UUID()
        // Every fixture subscribes to at least one of these events. Markers bypass
        // writes, so keyless and refused-write fixtures use the same FIFO boundary.
        for event: StorageEvent in [.insert, .update, .delete] {
            await marker(storage, TableChange(table: table, event: event, rowKey: key))
        }
        return await withTaskGroup(of: [TableChange]?.self) { group in
            group.addTask {
                var changes: [TableChange] = []
                for await change in mailbox.arrivals {
                    if change.rowKey == key { return changes }
                    changes.append(change)
                }
                return nil
            }
            group.addTask {
                // Hang guard only: the injected marker must arrive.
                try? await Task.sleep(for: .seconds(10))
                return nil
            }
            let changes = await group.next() ?? nil
            group.cancelAll()
            if let changes { return changes }
            Issue.record("Conformance observer marker did not arrive")
            return []
        }
    }
}
