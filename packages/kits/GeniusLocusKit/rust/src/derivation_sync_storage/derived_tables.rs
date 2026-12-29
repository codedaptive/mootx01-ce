// derivation_sync_storage/derived_tables.rs — DERIVED_TABLES, the tables whose outbound visibility
// follows their source drawer.

/// Derived tables whose outbound visibility follows their source drawer.
pub const DERIVED_TABLES: &[&str] = &["kg_facts", "derivation_results", "derivation_result_parts",
    "fact_derivation_bindings", "kg_fact_canonical_values", "derivation_work_claims"];
