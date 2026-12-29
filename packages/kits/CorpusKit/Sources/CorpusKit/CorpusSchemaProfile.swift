// CorpusSchemaProfile.swift
//
// The operating-profile schema declarations. Each table belongs to one
// component declaration, which creates it under its own kit ID; a profile
// declares no table and records only the profile version. The component lists
// are in CorpusSchemaProfile+AttachedComponents.swift and
// CorpusSchemaProfile+StandaloneComponents.swift. The operating mode, the
// index-unit policy and their validation are in CorpusOperatingMode.swift,
// CorpusIndexUnitPolicy.swift and CorpusContentConfiguration.swift.
//
// The `BundleStore` declaration (chunks + corpus_metadata) serves the 1.0
// standalone `Corpus` surface. It is not a component of either profile and
// must not be imported into `GeniusLocusKitSchema`.

import PersistenceKit

/// The two published operating profiles: their version declarations and the
/// component declarations that own their tables.
public enum CorpusSchemaProfile {

    /// The standalone profile's version row. It declares no table, index or
    /// migration; `standaloneComponentDeclarations` own the tables and open first.
    public static func standaloneDeclaration() -> SchemaDeclaration {
        versionDeclaration(kitID: "CorpusKitStandalone", components: standaloneComponentDeclarations)
    }

    /// The attached profile's version row. It declares no table, index or
    /// migration; `attachedComponentDeclarations` own the tables and open first.
    public static var attachedDeclaration: SchemaDeclaration {
        versionDeclaration(kitID: "CorpusKitAttached", components: attachedComponentDeclarations)
    }

    /// Table names no attached component may declare: the exclusion list the
    /// profile test and the migration verifier assert.
    public static let attachedExcludedTables: Set<String> = [
        "chunks", "corpus_metadata", "corpus_documents",
        "corpus_passages", "corpus_index_configuration",
        "removed_sources", "corpus_content_changes",
        // The standalone `Corpus` erasure fact (S-211); a GLK estate erases
        // through LocusKit's erasure ledger instead.
        "corpus_erasures", "corpus_sync_engine_state"
    ]

    /// A profile's version is the sum of its components' declared versions, so
    /// a component bump moves the profile with no second number to maintain.
    private static func versionDeclaration(kitID: String, components: [SchemaDeclaration]) -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: components.reduce(0) { $0 + $1.version }, tables: [])
    }
}
