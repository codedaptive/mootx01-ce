//! `VectorRepresentationClaims`: the ledger's kit ids, schema ledger and schema.

use super::*;

impl VectorRepresentationClaims {
    /// The kit id this ledger's schema-version row is keyed by. The single
    /// source for `schema_declaration().kit_id`; `FORMER_KIT_IDS` lists the
    /// ids that row carried under earlier names of the kit.
    pub const KIT_ID: &'static str = "SynapseKitClaims";

    pub const FORMER_KIT_IDS: &'static [&'static str] = &["VectorKitClaims"];

    pub fn prepare_schema_ledger(storage: &dyn Storage) -> Result<(), SynapseKitError> {
        crate::vector_store::prepare_schema_ledger_for(storage, Self::FORMER_KIT_IDS, Self::KIT_ID)
    }

    pub fn schema_declaration() -> SchemaDeclaration {
        SchemaDeclaration::new(
            Self::KIT_ID,
            1,
            vec![TableDeclaration::new(
                "vector_rep_claims",
                vec![
                    ColumnDeclaration::text("model_id"),
                    ColumnDeclaration::text("model_version"),
                    ColumnDeclaration::int("vector_index"),
                    // The claiming lane, e.g. "corpus" or "glk-encode".
                    ColumnDeclaration::text("consumer"),
                    ColumnDeclaration::timestamp("claimed_at"),
                ],
                vec![
                    "model_id".to_string(),
                    "model_version".to_string(),
                    "vector_index".to_string(),
                    "consumer".to_string(),
                ],
            )],
        )
        .with_indices(vec![IndexDeclaration::new(
            "idx_vector_rep_claims_consumer",
            "vector_rep_claims",
            vec!["consumer".to_string()],
        )])
    }
}
