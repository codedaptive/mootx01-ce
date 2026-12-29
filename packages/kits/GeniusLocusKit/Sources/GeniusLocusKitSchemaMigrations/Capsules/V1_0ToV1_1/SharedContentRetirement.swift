#if GLK_MIGRATION_V1_0_TO_V1_1
// SharedContentRetirement.swift

import CorpusKit
import CorpusKitProviders
import Foundation
import MootProductIdentity
import GeniusLocusKit
import LocusKit
import OSLog
import PersistenceKit
import SynapseKit

// MARK: - Retirement declaration

/// The DECLARED PersistenceKit migration that retires the legacy copy-lane
/// tables. Registered under the "CorpusKit" kit ID the legacy BundleStore
/// recorded, stepping every accepted legacy version to the retired layout
/// (v4). Every supported backend executes the operations through its own
/// emitter.
enum SharedContentRetirement {
    static let retiredVersion = 4

    static var declaration: SchemaDeclaration {
        let operations: [SchemaOperation] = [
            .dropIndex(name: "idx_chunks_source"),
            .dropIndex(name: "idx_chunks_hlc"),
            .dropTable(name: "chunks"),
            .dropTable(name: "corpus_metadata")
        ]
        return SchemaDeclaration(
            kitID: "CorpusKit",
            version: retiredVersion,
            tables: [],
            indices: [],
            migrations: [
                // Every accepted legacy era steps through the same
                // retirement: v2 (pre corpus_metadata) and v3 (pre-cutover).
                Migration(fromVersion: 2, toVersion: 3, operations: []),
                Migration(fromVersion: 3, toVersion: retiredVersion, operations: operations)
            ]
        )
    }
}
#endif
