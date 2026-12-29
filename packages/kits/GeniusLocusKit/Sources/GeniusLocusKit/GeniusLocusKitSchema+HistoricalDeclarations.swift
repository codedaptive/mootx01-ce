// GeniusLocusKitSchema+HistoricalDeclarations.swift
//
// The frozen 1.14, 1.13, 1.12, 1.11 and pre-derivation composites (composite: GeniusLocusKitSchema.swift).

import Foundation
import LocusKit
import SynapseKit
import CorpusKit
import CorpusKitProviders
import PersistenceKit

extension GeniusLocusKitSchema {

    /// Frozen 1.14 composite: LocusKit v21, before the v22 template mask
    /// (ADR-037). The frozen 1.15 composite without `kg_facts.template_bitmap`,
    /// one version lower: its LocusKit contribution holds at v21 because the
    /// 1.15 one holds at v22. The 1.14 → 1.15 capsule's fixtures and frozen
    /// 1.14 estates use it.
    public static var preTemplateMaskEstateSchemaDeclaration: SchemaDeclaration {
        let current = preQualityRankEstateSchemaDeclaration
        return SchemaDeclaration(kitID: kitID, version: current.version - 1,
            tables: current.tables.map { table in
                table.name == "kg_facts" ? stripping(table, without: ["template_bitmap"]) : table
            }, indices: current.indices)
    }

    /// Frozen 1.13 composite: excludes the fact-marker column and the preferred-worker store.
    public static var preP14EstateSchemaDeclaration: SchemaDeclaration {
        let previous = preTemplateMaskEstateSchemaDeclaration
        let worker = PreferredWorkerStore.schemaDeclaration
        return SchemaDeclaration(kitID: kitID, version: previous.version - 1 - worker.version,
            tables: previous.tables.filter { table in !worker.tables.contains { $0.name == table.name } }.map { table in
                table.name == "kg_facts" ? preP14LocusTables.first { $0.name == "kg_facts" }! : table
            }, indices: previous.indices.filter { index in !worker.indices.contains { $0.name == index.name } })
    }

    /// LocusKit hops after v20, the pre-fact-marker layout: v21 (the fact
    /// marker), v22 (the template mask) and any later hop. preP11, preP06 and
    /// preP03 subtract them; preTemplateMask and preP14 take their LocusKit
    /// contribution from preQualityRank.
    private static var locusHopsAfterPreP14: Int { LocusKitSchema.version - 20 }

    /// LocusKit tables at v20: kg_facts without the v21 marker and the v22 mask.
    private static var preP14LocusTables: [TableDeclaration] {
        locusKitTables.map { table in
            table.name == "kg_facts" ? stripping(table, without: ["derivation_result_id", "template_bitmap"]) : table
        }
    }

    static func stripping(_ table: TableDeclaration, without columns: Set<String>) -> TableDeclaration {
        TableDeclaration(name: table.name,
            columns: table.columns.filter { !columns.contains($0.name) },
            primaryKey: table.primaryKey, uniqueConstraints: table.uniqueConstraints,
            generatedColumns: table.generatedColumns, appendOnly: table.appendOnly, hashable: table.hashable)
    }

    /// Historical composite layout used only to validate a frozen estate that
    /// predates the derivation layer. It keeps every earlier table and index and opens read-only.
    public static var preP03EstateSchemaDeclaration: SchemaDeclaration {
        SchemaDeclaration(
            kitID: kitID,
            version: version - locusHopsAfterPreP14 - corpusHopsAfterV15 - PreferredWorkerStore.schemaDeclaration.version - DerivationStore.schemaDeclaration.version
                - FactDerivationBindingStore.schemaDeclaration.version
                - WingLexiconStore.payloadSchemaDeclaration.version
                - FactCanonicalValueStore.schemaDeclaration.version,
            tables: preP14LocusTables + vectorKitTables + claimsTables + corpusKitTables
                + EstateFormatStore.schemaDeclaration.tables + grantsTables + matrixRecordsTables,
            indices: locusKitIndices + vectorKitIndices + claimsIndices + corpusKitIndices
                + MatrixRecordStore.schemaDeclaration.indices
        )
    }

    /// Frozen 1.12 composite: derivation and lexicon tables are present; canonical-value
    /// and preferred-worker tables are absent. Migration retries use this layout so an older
    /// capsule never installs a future table.
    public static var preP11EstateSchemaDeclaration: SchemaDeclaration {
        SchemaDeclaration(
            kitID: kitID,
            version: version - locusHopsAfterPreP14 - corpusHopsAfterV15 - derivationHopsAfterV1 - PreferredWorkerStore.schemaDeclaration.version
                - FactCanonicalValueStore.schemaDeclaration.version,
            tables: preP14LocusTables + vectorKitTables + claimsTables + corpusKitTables
                + EstateFormatStore.schemaDeclaration.tables + grantsTables + matrixRecordsTables
                + v1DerivationTables + FactDerivationBindingStore.schemaDeclaration.tables
                + WingLexiconStore.payloadSchemaDeclaration.tables,
            indices: locusKitIndices + vectorKitIndices + claimsIndices + corpusKitIndices
                + MatrixRecordStore.schemaDeclaration.indices
                + DerivationStore.schemaDeclaration.indices + FactDerivationBindingStore.schemaDeclaration.indices
                + WingLexiconStore.payloadSchemaDeclaration.indices
        )
    }

    /// Frozen 1.11 composite: derivation tables exist; lexicon, canonical-value, and
    /// preferred-worker tables do not.
    public static var preP06EstateSchemaDeclaration: SchemaDeclaration {
        SchemaDeclaration(
            kitID: kitID,
            version: version - locusHopsAfterPreP14 - corpusHopsAfterV15 - derivationHopsAfterV1 - PreferredWorkerStore.schemaDeclaration.version
                - WingLexiconStore.payloadSchemaDeclaration.version - FactCanonicalValueStore.schemaDeclaration.version,
            tables: preP14LocusTables + vectorKitTables + claimsTables + corpusKitTables
                + EstateFormatStore.schemaDeclaration.tables + grantsTables + matrixRecordsTables
                + v1DerivationTables + FactDerivationBindingStore.schemaDeclaration.tables,
            indices: locusKitIndices + vectorKitIndices + claimsIndices + corpusKitIndices
                + MatrixRecordStore.schemaDeclaration.indices
                + DerivationStore.schemaDeclaration.indices + FactDerivationBindingStore.schemaDeclaration.indices
        )
    }
}
