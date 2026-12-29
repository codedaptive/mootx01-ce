// DrawerStore+DebtPredicates.swift
//
// The shared debt and holder predicates: active, vector-debt and retired
// holder kg-fact rows; span-index, subject and fact-extraction drawer rows.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Active: a declared Cluster A raw (`DeclaredStateRaws.currentlyBelieved`).
    /// Reads AND it onto the index predicates, which admit undeclared raws too.
    static var activeFactPredicate: StoragePredicate {
        DeclaredStateRaws.membership(Column(table: "kg_facts", name: "g_state_cluster"),
                                     DeclaredStateRaws.currentlyBelieved)
    }

    /// Raws below `RowState.activeClusterUpperBoundRaw` with bit 14 clear. This
    /// is the predicate of the partial indices `idx_kg_facts_vector_debt_bytes` and
    /// `idx_kg_facts_vector_debt_count` (`LocusKitSchema.indices`), so its text
    /// is fixed: changing an index WHERE is a schema change that needs an
    /// `mootx01 upgrade` migration. It therefore also admits undeclared raws
    /// 4-15, which are retired, and every read ANDs `activeFactPredicate`.
    static var factVectorDebtPredicate: StoragePredicate {
        .and([
            .lt(Column(table: "kg_facts", name: "g_state_cluster"),
                .int(Int64(RowState.activeClusterUpperBoundRaw))),
            .bitmaskNone(Column(table: "kg_facts", name: "operationalBitmap"),
                         mask: KGFact.factVectorsIndexedFlag),
        ])
    }

    /// Raws at or above `RowState.activeClusterUpperBoundRaw` with bit 14 set.
    /// This is the predicate of the partial index `idx_kg_facts_vector_holders_bytes`
    /// (`LocusKitSchema.indices`): SQLite uses a partial index only for a query
    /// whose WHERE carries the index's own terms, so both read this one value.
    /// Undeclared raws 4-15 sit below this floor; `undeclaredHolderPredicate`
    /// reads them.
    static var retiredFactVectorHolderPredicate: StoragePredicate {
        .and([
            .gte(Column(table: "kg_facts", name: "g_state_cluster"),
                 .int(Int64(RowState.activeClusterUpperBoundRaw))),
            .bitmaskAll(Column(table: "kg_facts", name: "operationalBitmap"),
                        mask: KGFact.factVectorsIndexedFlag),
        ])
    }

    /// Undeclared raws 4-15 (`DeclaredStateRaws.undeclaredBelowKnewPast`) with
    /// bit 14 set: the retired holders that sit below the index's floor.
    static var undeclaredHolderPredicate: StoragePredicate {
        let raws = DeclaredStateRaws.undeclaredBelowKnewPast
        let cluster = Column(table: "kg_facts", name: "g_state_cluster")
        return .and([
            .gte(cluster, .int(raws.lowerBound)),
            .lte(cluster, .int(raws.upperBound)),
            .bitmaskAll(Column(table: "kg_facts", name: "operationalBitmap"),
                        mask: KGFact.factVectorsIndexedFlag),
        ])
    }

    /// Active, non-empty, bit 27 clear. Also the predicate of the partial
    /// indices `idx_drawers_span_debt_bytes` and `idx_drawers_span_debt_count`
    /// (`LocusKitSchema.indices`): SQLite uses a partial index only for a
    /// query whose WHERE carries the index's own terms, so all read this value.
    static var spanIndexDebtPredicate: StoragePredicate {
        .and([
            .isNull(Column(table: "drawers", name: "tombstonedAt")),
            .neq(Column(table: "drawers", name: "content"), .text("")),
            .bitmaskNone(Column(table: "drawers", name: "operationalBitmap"),
                         mask: DrawerFeatureFlags.spanIndexed.rawValue),
        ])
    }

    static func subjectDebtPredicate(
        includingPipelines pipelines: [String], refusedBy: String? = nil
    ) -> StoragePredicate {
        let nullSubject: StoragePredicate
        if let refusedBy {
            nullSubject = .and([
                .isNull(Column(table: "drawers", name: "subject")),
                .or([
                    .isNull(Column(table: "drawers", name: "subject_pipeline_version")),
                    .neq(Column(table: "drawers", name: "subject_pipeline_version"),
                         .text(Self.subjectRefusedMarker(for: refusedBy))),
                ]),
            ])
        } else {
            nullSubject = .isNull(Column(table: "drawers", name: "subject"))
        }
        var subjectClauses: [StoragePredicate] = [nullSubject]
        for pipeline in pipelines {
            subjectClauses.append(
                .eq(Column(table: "drawers", name: "subject_pipeline_version"),
                    .text(pipeline)))
        }
        return .and([
            .isNull(Column(table: "drawers", name: "tombstonedAt")),
            .neq(Column(table: "drawers", name: "content"), .text("")),
            .or(subjectClauses),
            .bitmaskNone(Column(table: "drawers", name: "operationalBitmap"),
                         mask: DrawerFeatureFlags.subjectNotSubject.rawValue),
        ])
    }

    static var factExtractionDebtPredicate: StoragePredicate {
        .and([
            Self.factExtractionSourcePredicate,
            .neq(Column(table: "drawers", name: "content"), .text("")),
            .bitmaskNone(Column(table: "drawers", name: "operationalBitmap"),
                         mask: DrawerFeatureFlags.factsExtracted.rawValue),
        ])
    }
}
