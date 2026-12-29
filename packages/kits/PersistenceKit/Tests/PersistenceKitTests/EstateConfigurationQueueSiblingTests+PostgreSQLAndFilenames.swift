// EstateConfigurationQueueSiblingTests+PostgreSQLAndFilenames.swift

import Testing
import Foundation
import PersistenceKit

extension EstateConfigurationQueueSiblingTests {
    // ──────────────────────────────────────────────────────────────────────
    // PostgreSQL backend: not implemented, must fail loud
    // ──────────────────────────────────────────────────────────────────────

    /// The PostgreSQL queue-sibling branch is not implemented.
    /// Calling `queueSibling` on a PostgreSQL estate must throw
    /// `StorageError.featureGated`, never silently return a wrong config.
    @Test func postgresqlSiblingThrowsFeatureGated() throws {
        let config = EstateConfiguration(
            estateID: UUID(),
            backend: .postgresql(connectionString: "postgresql://localhost/test")
        )
        #expect(throws: StorageError.self) {
            _ = try config.queueSibling(filename: "queue.sqlite")
        }
        // Narrower check: verify it is specifically featureGated.
        do {
            _ = try config.queueSibling(filename: "queue.sqlite")
            Issue.record("Expected StorageError.featureGated to be thrown")
        } catch StorageError.featureGated {
            // Correct — the unimplemented branch fails loud.
        } catch {
            Issue.record("Expected featureGated, got \(error)")
        }
    }

    // ──────────────────────────────────────────────────────────────────────
    // Determinism: different filenames produce different sibling IDs
    // ──────────────────────────────────────────────────────────────────────

    /// Two different filenames applied to the same parent produce different
    /// sibling estate IDs, ensuring each named sibling is distinct.
    @Test func differentFilenamesProduceDifferentIDs() throws {
        let parentID = UUID()
        let config = EstateConfiguration(
            estateID: parentID,
            backend: .sqlite(url: URL(fileURLWithPath: "/tmp/e/estate.sqlite"))
        )
        let q = try config.queueSibling(filename: "queue.sqlite")
        let d = try config.queueSibling(filename: "drain.sqlite")
        #expect(q.estateID != d.estateID)
    }
}
