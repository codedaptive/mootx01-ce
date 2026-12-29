import Foundation
import SubstrateML
import PersistenceKit

extension LocusKitSchema {
    public static var schema: SchemaDeclaration {
        SchemaDeclaration(
            kitID: kitID,
            version: version,
            tables: [
                drawersTable,
                tunnelsTable,
                diaryTable,
                manifestTable,
                kgFactsTable,
                proposalsTable,
                associationsTable,
                learnedReferencesTable,
                sourceCatalogTable,
                nodeBundlesTable,
                containerFingerprintsTable,
                recallTraceTable,
                keysTable,
                nodesTable,
                ErasureLedgerSchema.ledgerTable,
                SnapshotSchema.registryTable,
                SnapshotSchema.attestationsTable,
                encoderModelsTable,
                factExtractorModelsTable,
            ],
            indices: indices
        )
    }
}
