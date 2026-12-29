// GeniusLocusKitSchema+ComponentTables.swift
//
// The component table lists the composites are built from (composite: GeniusLocusKitSchema.swift).

import Foundation
import LocusKit
import SynapseKit
import CorpusKit
import CorpusKitProviders
import PersistenceKit

extension GeniusLocusKitSchema {

    // MARK: - Component table lists

    /// The LocusKit tables, extracted from `LocusKitSchema.schema`.
    ///
    /// Derived rather than copied, so a LocusKit table addition reaches the
    /// GLK composite without a second edit here.
    static var locusKitTables: [TableDeclaration] {
        LocusKitSchema.schema.tables
    }

    static var locusKitIndices: [IndexDeclaration] {
        LocusKitSchema.schema.indices
    }

    /// The SynapseKit vector table, extracted from `VectorStore.schemaDeclaration`.
    static var vectorKitTables: [TableDeclaration] {
        VectorStore.schemaDeclaration.tables
    }

    static var vectorKitIndices: [IndexDeclaration] {
        VectorStore.schemaDeclaration.indices
    }

    /// The tables of CorpusKit's attached components a frozen estate holds:
    /// every component table except those CorpusKitAttached added after v15.
    static var corpusKitTables: [TableDeclaration] {
        CorpusSchemaProfile.attachedComponentDeclarations.flatMap(\.tables)
            .filter { !corpusTablesAfterV15.contains($0.name) }
    }

    /// The attached tables CorpusKitAttached added after v15, absent from every frozen composite.
    static let corpusTablesAfterV15: Set<String> = ["corpus_provider_basis_meta"]

    static var corpusKitIndices: [IndexDeclaration] {
        CorpusSchemaProfile.attachedComponentDeclarations.flatMap(\.indices)
    }

    /// The SynapseKit representation-consumer ledger (`vector_rep_claims`) —
    /// ownership state the scoped lifecycle paths consult; hydrate/flush
    /// must carry it with the vectors it describes.
    static var claimsTables: [TableDeclaration] {
        VectorRepresentationClaims.schemaDeclaration.tables
    }

    static var claimsIndices: [IndexDeclaration] {
        VectorRepresentationClaims.schemaDeclaration.indices
    }

    /// The GLK grant authorization table. Grant issuance and revocation state is
    /// security-sensitive estate state, so hydrate/flush must snapshot it with
    /// drawers, vectors, and corpus rows.
    static var grantsTables: [TableDeclaration] {
        [GrantStore.grantsTable]
    }

    /// Composite addend for GLK-owned grant authorization state.
    static let grantsSchemaVersion = 1

    /// The matrix record tables, owned by `MatrixRecordStore.schemaDeclaration`.
    static var matrixRecordsTables: [TableDeclaration] {
        MatrixRecordStore.schemaDeclaration.tables
    }

    /// Composite addend for the GLK matrix snapshot table.
    static let matrixRecordsSchemaVersion = MatrixRecordStore.schemaDeclaration.version

}
