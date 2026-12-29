//! `DerivationStore` schema declaration and constructor.

use std::sync::Arc;
use persistence_kit::{ColumnDeclaration as C, IndexDeclaration, Migration, SchemaDeclaration, SchemaOperation, Storage, TableDeclaration};
use crate::derivations::*;

impl DerivationStore {
    /// Version 2 adds `derivation_results.quality_rank`: the rank this
    /// device's own acceptance gave the result (`commit` writes it for an
    /// accepted or a retained result; NULL for a row this device never
    /// ranked). It is policy-local, so the sync declaration excludes it
    /// (`DerivationTransferTables`): a peer's rank never arrives, and this
    /// device's never leaves. An existing estate gains the column through the
    /// 1.15 → 1.16 format capsule (`mootx01 upgrade`); the v1 → v2 step is
    /// idempotent.
    pub fn schema_declaration() -> SchemaDeclaration {
        let table = |name: &str, cols: Vec<C>| TableDeclaration::new(name, cols, vec!["id".into()]);
        SchemaDeclaration::new("GeniusLocusKitDerivations", 2, vec![
            table("derivation_results", vec![C::text("id"), C::text("result_digest"),
                C::text("work_key_digest"), C::text("source_id"), C::text("task_id"),
                C::text("quality_profile_id"), C::text("outcome"), C::int("created_at"), C::blob("envelope"),
                C::int("quality_rank").nullable()]),
            table("derivation_result_parts", vec![C::text("id"), C::text("result_id"),
                C::text("artifact_id"), C::int("part_index"), C::text("digest"), C::blob("payload")])
                .with_unique_constraints(vec![vec!["result_id".into(), "artifact_id".into(), "part_index".into()]]),
            table("derivation_acceptance", vec![C::text("id"), C::text("work_key_digest"),
                C::text("result_id"), C::text("result_digest"), C::text("source_revision_digest"),
                C::int("quality_rank"), C::text("outcome")])
                .with_unique_constraints(vec![vec!["work_key_digest".into()]]),
        ]).with_indices(vec![
            IndexDeclaration::new("idx_derivation_results_source", "derivation_results", vec!["source_id".into(), "task_id".into()]),
            IndexDeclaration::new("idx_derivation_results_work", "derivation_results", vec!["work_key_digest".into()]),
            IndexDeclaration::new("idx_derivation_parts_result", "derivation_result_parts", vec!["result_id".into(), "artifact_id".into()]),
        ]).with_migrations(vec![Migration { from_version: 1, to_version: 2, operations: vec![SchemaOperation::AddColumn {
            table: "derivation_results".into(), column: C::int("quality_rank").nullable() }] }])
    }
    pub fn new(storage: Arc<dyn Storage>) -> Self { Self { storage, discard_fault: None } }
}
