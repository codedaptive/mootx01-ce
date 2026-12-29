/// What the ladder hops above `from` add or drop, for the upgrade report. One entry
/// per hop in ladder order.
pub(super) fn ladder_hop_objects(from: i32) -> String {
    [
        (19, "encoder_models, ssc_facts, subject trio, kg_facts identity trio, operationalAND, idx_drawers_filedAt, recall_trace attribution"),
        (20, "twelve kg_facts extraction columns, fact_extractor_models"),
        (21, "kg_facts.derivation_result_id"),
        (22, "kg_facts.template_bitmap"),
        (23, "eventTime NOT NULL, idx_drawers_eventTime"),
        (24, "idx_drawers_span_debt, idx_kg_facts_vector_debt, idx_kg_facts_vector_holders dropped"),
        (25, "snapshot_registry physical_time, logical_count, node_id"),
    ]
    .iter()
    .filter(|(to, _)| *to > from)
    .map(|(_, objects)| *objects)
    .collect::<Vec<_>>()
    .join("; ")
}
