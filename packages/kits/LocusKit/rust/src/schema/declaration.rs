use super::*;

pub fn schema() -> SchemaDeclaration {
    SchemaDeclaration {
        kit_id: KIT_ID.to_string(),
        version: SCHEMA_VERSION,
        tables: vec![
            drawers_table(),
            tunnels_table(),
            diary_table(),
            manifest_table(),
            kg_facts_table(),
            proposals_table(),
            associations_table(),
            learned_references_table(),
            source_catalog_table(),
            node_bundles_table(),
            container_fingerprints_table(),
            recall_trace_table(),
            keys_table(),
            nodes_table(),
            erasure_ledger_table(),
            persistence_kit::snapshot_registry::registry_table_declaration(),
            persistence_kit::snapshot_registry::attestations_table_declaration(),
            encoder_models_table(),
            fact_extractor_models_table(),
        ],
        indices: indices(),
        migrations: vec![],
    }
}
