import CorpusKit
import PersistenceKit
import SynapseKit
import Testing

package enum OlderLedger: String, Sendable, CustomTestStringConvertible {
    case basisAtVersion3, documentsAtVersion1, legacyVectorRow

    package var testDescription: String { rawValue }

    package func seed(_ storage: any Storage) async throws {
        switch self {
        case .basisAtVersion3:
            try await storage.migrate(to: SchemaDeclaration(
                kitID: BasisStore.schemaDeclaration.kitID, version: 3,
                tables: BasisStore.schemaDeclaration.tables))
        case .documentsAtVersion1:
            try await storage.migrate(to: SchemaDeclaration(
                kitID: CorpusDocumentStore.schemaDeclaration.kitID, version: 1,
                tables: CorpusDocumentStore.schemaDeclaration.tables))
        case .legacyVectorRow:
            let current = VectorStore.schemaDeclaration
            try await storage.migrate(to: SchemaDeclaration(
                kitID: "VectorKit", version: current.version, tables: current.tables,
                indices: current.indices, migrations: current.migrations))
        }
    }

    package var upgradedKitID: String {
        switch self {
        case .basisAtVersion3: "CorpusKitBasis"
        case .documentsAtVersion1: "CorpusKitDocuments"
        case .legacyVectorRow: "SynapseKit"
        }
    }

    package var storedVersion: Int {
        switch self {
        case .basisAtVersion3: 3
        case .documentsAtVersion1: 1
        case .legacyVectorRow: 0
        }
    }

    package var upgradedVersion: Int {
        switch self {
        case .basisAtVersion3: 5
        case .documentsAtVersion1: 2
        case .legacyVectorRow: VectorStore.schemaDeclaration.version
        }
    }
}
