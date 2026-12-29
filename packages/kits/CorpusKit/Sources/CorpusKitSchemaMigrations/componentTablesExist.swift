import CorpusKit
import PersistenceKit

/// Whether the store holds the tables `component` declares: true for all of them,
/// false for none.
///
/// Throws `migrationRequired` with stored version 0 when it holds only some. Stamping
/// would vouch for a missing table, and PersistenceKit does not create a kit with no
/// ledger row over tables that exist.
func componentTablesExist(_ storage: any Storage, _ component: SchemaDeclaration) async throws -> Bool {
    var present = 0
    for table in component.tables {
        let exists = try await CorpusSchemaGate.storeUnavailable("corpus migrate \(component.kitID)") {
            try await storage.tableExists(table.name)
        }
        if exists { present += 1 }
    }
    guard present == 0 || present == component.tables.count else {
        throw CorpusKitError.migrationRequired(stored: 0, required: component.version)
    }
    return present > 0
}
