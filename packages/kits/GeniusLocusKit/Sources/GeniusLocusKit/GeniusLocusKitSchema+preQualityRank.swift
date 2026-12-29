// GeniusLocusKitSchema+preQualityRank.swift
//
// The frozen 1.15 composite and the GeniusLocusKitDerivations v1 declaration (composite: GeniusLocusKitSchema.swift).

import Foundation
import LocusKit
import SynapseKit
import CorpusKit
import CorpusKitProviders
import PersistenceKit

extension GeniusLocusKitSchema {

    /// Frozen 1.15 composite: LocusKit v22 and GeniusLocusKitDerivations v1,
    /// before `derivation_results.quality_rank`. The current composite without
    /// that column, lower by the LocusKit hops after v22, the CorpusKitAttached
    /// hops after v15 and the derivation hops after v1. The 1.15 → 1.16 capsule's fixtures and frozen 1.15
    /// estates use it.
    public static var preQualityRankEstateSchemaDeclaration: SchemaDeclaration {
        let current = replicationDeclaration
        return SchemaDeclaration(kitID: kitID, version: version - locusHopsAfterV22 - corpusHopsAfterV15 - derivationHopsAfterV1,
            tables: current.tables.filter { !corpusTablesAfterV15.contains($0.name) }.map { table in
                table.name == "derivation_results" ? stripping(table, without: ["quality_rank"]) : table
            }, indices: current.indices)
    }

    /// LocusKit hops after v22. Format 1.15 shipped with LocusKit v22; later
    /// LocusKit hops carry no format of their own, so they must not move the
    /// frozen 1.15 version (or the 1.14 and 1.13 versions derived from it).
    private static var locusHopsAfterV22: Int { LocusKitSchema.version - 22 }

    /// GeniusLocusKitDerivations hops after v1: v2 adds
    /// `derivation_results.quality_rank`. Every composite frozen before
    /// format 1.16 subtracts them; a later derivation hop raises the count by
    /// itself.
    static var derivationHopsAfterV1: Int { DerivationStore.schemaDeclaration.version - 1 }

    /// GeniusLocusKitDerivations tables at v1: `derivation_results` without
    /// the v2 rank.
    static var v1DerivationTables: [TableDeclaration] {
        DerivationStore.schemaDeclaration.tables.map { table in
            table.name == "derivation_results" ? stripping(table, without: ["quality_rank"]) : table
        }
    }

    /// Frozen GeniusLocusKitDerivations v1: the derivation tables before
    /// `derivation_results.quality_rank`, with no migration ladder. Only
    /// `openExisting` takes it, on an estate whose derivations ledger records
    /// v1 (a format 1.15 or older estate), because the live v2 declaration
    /// fails that ledger gate. Format capsules use it; nothing creates it.
    package static var derivationsV1Declaration: SchemaDeclaration {
        SchemaDeclaration(kitID: DerivationStore.schemaDeclaration.kitID, version: 1,
            tables: v1DerivationTables, indices: DerivationStore.schemaDeclaration.indices)
    }
}
