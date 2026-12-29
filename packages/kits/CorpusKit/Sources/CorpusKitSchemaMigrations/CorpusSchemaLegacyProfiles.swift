import CorpusKit
import PersistenceKit

/// The table-carrying profile declarations of a pre-split store, whose tables
/// are recorded under the profile's kit ID alone. Only the upgrade uses them, to
/// bring such a store's tables to the split layout before it records each component.
///
/// The versions are literals, and the tables, indices and step operations come from
/// `CorpusSplitComponents`, not from the live components: a component bump must not
/// move this ladder, which ends at the last version that carried tables.
package enum CorpusSchemaLegacyProfiles {

    /// The attached profile with its components' tables, at version 17.
    package static var attached: SchemaDeclaration {
        profile(
            kitID: CorpusSchemaProfile.attachedDeclaration.kitID, version: 17,
            owners: CorpusSplitComponents.attached,
            migrations: [
                Migration(fromVersion: 15, toVersion: 16, operations: addSharedRowsIndex),
                Migration(fromVersion: 16, toVersion: 17, operations: createBasisMeta),
            ])
    }

    /// The standalone profile with its components' tables, at version 20, or 21
    /// with the `StandalonePassages` trait. `passageIndexing` adds the passage
    /// table and its index; only a build with that trait may pass true.
    package static func standalone(passageIndexing: Bool) -> SchemaDeclaration {
#if CORPUSKIT_STANDALONE_PASSAGES
        let version = 21
        let passages = passageIndexing ? [CorpusSplitComponents.passages] : []
#else
        precondition(!passageIndexing, "standalone passage indexing is not compiled in this build")
        let version = 20
        let passages: [SchemaDeclaration] = []
#endif
        return profile(
            kitID: CorpusSchemaProfile.standaloneDeclaration().kitID, version: version,
            owners: CorpusSplitComponents.standalone + passages,
            migrations: [
                Migration(fromVersion: version - 3, toVersion: version - 2, operations: addSharedRowsIndex),
                // The sync-state stamp. It carries the index too: a store can be
                // recorded at this step's start version without it, and the
                // operation skips an index that exists.
                Migration(fromVersion: version - 2, toVersion: version - 1, operations: addSharedRowsIndex),
                Migration(fromVersion: version - 1, toVersion: version, operations: createBasisMeta),
            ])
    }

    private static let addSharedRowsIndex: [SchemaOperation] = [
        .addIndex(CorpusSplitComponents.sharedRowsRetainedIndex)
    ]
    private static let createBasisMeta: [SchemaOperation] = [.createTable(CorpusSplitComponents.basisMetaTable)]

    private static func profile(
        kitID: String, version: Int, owners: [SchemaDeclaration], migrations: [Migration]
    ) -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: kitID, version: version, tables: owners.flatMap(\.tables),
            indices: owners.flatMap(\.indices), migrations: migrations)
    }
}
