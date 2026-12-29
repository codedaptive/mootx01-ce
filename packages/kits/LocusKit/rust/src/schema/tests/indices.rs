// codechi:test zut
use super::super::*;

/// Index set carries every index name, in declaration order. Must stay identical to the
/// other port's declaration. The bit-range functional
/// indices reference the generated columns by name.
#[test]
fn index_names_match_swift_order() {
    let names: Vec<String> = indices().iter().map(|i| i.name.clone()).collect();
    assert_eq!(
        names,
        vec![
            "idx_drawers_parent_node_id",
            "idx_drawers_sourceFile",
            "idx_drawers_tombstoned",
            "idx_drawers_lineageID",
            "idx_drawers_udcCode",
            "idx_drawers_filedAt",
            "idx_drawers_eventTime",
            "idx_drawers_span_debt_bytes",
            "idx_drawers_span_debt_count",
            "idx_drawers_active_id_bytes",
            "idx_drawers_provenance_source",
            "idx_drawers_provenance_confirmation",
            "idx_drawers_operational_channel",
            "idx_drawers_state_cluster",
            "idx_tunnels_source",
            "idx_tunnels_target",
            "idx_tunnels_kind_source_drawer",
            "idx_tunnels_kind_target_drawer",
            "idx_diary_agent",
            "idx_diary_wing",
            "idx_diary_filedAt",
            "idx_kg_facts_sourceDrawer",
            "idx_kg_facts_subject",
            "idx_kg_facts_state_cluster",
            "idx_kg_facts_vector_holders_bytes",
            "idx_kg_facts_vector_debt_bytes",
            "idx_kg_facts_vector_debt_count",
            "idx_proposals_target",
            "idx_proposals_udcCode",
            "idx_proposals_state_cluster",
            "idx_associations_source",
            "idx_associations_target",
            "idx_associations_udcCode",
            "idx_learned_references_handle",
            "idx_learned_references_source",
            "idx_learned_references_udcCode",
            "idx_source_catalog_handle",
            "idx_recall_trace_target",
            "idx_recall_trace_recalledAt",
            "idx_nodes_parent_id",
            "idx_nodes_parent_lookup",
            "idx_nodes_depth_lookup",
        ]
    );
}
