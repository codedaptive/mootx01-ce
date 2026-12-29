// UpgradeCommand+ladderHopObjects.swift
//
// What the schema ladder hops above a stored version add or drop, for the
// upgrade report.

import Foundation

extension UpgradeCommand {
    /// What the ladder hops above `from` add or drop, for the upgrade report. One entry
    /// per hop in ladder order.
    static func ladderHopObjects(from: Int) -> String {
        [
            (19, "encoder_models, ssc_facts, subject trio, kg_facts identity trio, operationalAND, idx_drawers_filedAt, recall_trace attribution"),
            (20, "twelve kg_facts extraction columns, fact_extractor_models"),
            (21, "kg_facts.derivation_result_id"),
            (22, "kg_facts.template_bitmap"),
            (23, "eventTime NOT NULL, idx_drawers_eventTime"),
            (24, "idx_drawers_span_debt, idx_kg_facts_vector_debt, idx_kg_facts_vector_holders dropped"),
            (25, "snapshot_registry physical_time, logical_count, node_id"),
        ].filter { $0.0 > from }.map { $0.1 }.joined(separator: "; ")
    }
}
