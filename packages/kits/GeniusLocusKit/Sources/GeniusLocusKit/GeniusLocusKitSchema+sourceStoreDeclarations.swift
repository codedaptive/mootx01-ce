// GeniusLocusKitSchema+sourceStoreDeclarations.swift
//
// The per-kit source-store declarations and their attach on open (composite: GeniusLocusKitSchema.swift).

import Foundation
import LocusKit
import SynapseKit
import CorpusKit
import CorpusKitProviders
import PersistenceKit

extension GeniusLocusKitSchema {

    /// The per-kit declarations every source store records under its own kit
    /// ID: `provision` opens each one on a new estate, LocusOnly included
    /// (GeniusLocusKit+provision.swift). The preferred worker, derivation, fact binding,
    /// wing-lexicon payload and canonical value declarations are also
    /// `componentDeclarations`, which a LocusOnly or CorpusOnly estate never
    /// opens as a set; the estate preferences table is not one of them.
    package static var sourceStoreDeclarations: [SchemaDeclaration] {
        [PreferredWorkerStore.schemaDeclaration, DerivationStore.schemaDeclaration,
         FactDerivationBindingStore.schemaDeclaration, WingLexiconStore.payloadSchemaDeclaration,
         FactCanonicalValueStore.schemaDeclaration, EstatePreferenceTable.schemaDeclaration]
    }

    /// Register on `storage`, with `openExisting` (no DDL, no write), every
    /// source-store declaration whose ledger records exactly its version, so
    /// the tables an existing estate already holds are declared on this storage
    /// instance before any GLK read or write there (S-205 item 5, S-225). A
    /// declaration whose ledger reads 0 is skipped: the estate does not have it
    /// yet, and `provision` or `mootx01 upgrade` creates it. One whose ledger
    /// records another version is skipped too: the format gate refuses that
    /// estate, or its migration capsule or the frozen composite registers the
    /// layout it holds. Throws when a recorded table fails validation.
    ///
    /// The format table's declaration is attached first by the same rule:
    /// GLK's acceptance source reads `glk_estate_format` and
    /// `derivation_acceptance` for LocusKit's fact readers
    /// (`FactDerivationBindingStore`), on the storage GLK hands them, and
    /// cannot declare either, so both are declared once open returns.
    package static func attachRecordedSourceStoreDeclarations(on storage: any Storage) async throws {
        for schema in [EstateFormatStore.schemaDeclaration] + sourceStoreDeclarations {
            guard try await storage.currentSchemaVersion(for: schema.kitID) == schema.version else { continue }
            try await storage.openExisting(schema: schema)
        }
    }
}
