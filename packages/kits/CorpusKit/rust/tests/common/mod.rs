//! Shared test-support for the CorpusKit unit-group suites (`tests/main.rs`).
//!
//! Files under `tests/` subdirectories are not compiled as their own test
//! binaries, so this module is the Rust home for helpers several suites share.
//! It is declared once, as `mod common;` in `tests/main.rs`; sibling suites reach
//! it as `crate::common`.

pub mod counts_integrity;
pub mod error_text_vectors;
pub mod legacy_ledger;
pub mod schema_store;

use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};
use std::sync::Arc;

/// The `vectors` predicate for `item_id`'s lane-0 random-indexing row in the
/// model's serving generation, read from `vector_generations`. A young-basis
/// settle publishes a new generation and leaves the superseded one's rows for
/// reclaim, so only the serving generation's rows are the record's vectors.
pub fn serving_lane_zero_row(storage: &Arc<dyn Storage>, item_id: &str) -> StoragePredicate {
    let registry = storage.row_store().query(
        "vector_generations",
        Some(&StoragePredicate::Eq(
            Column::new("vector_generations", "model_id"),
            TypedValue::Text("random-indexing-v1".into()),
        )),
        &[],
        Some(1),
        None,
    ).unwrap();
    let Some(TypedValue::Int(serving)) = registry[0].get("serving_generation").cloned() else {
        panic!("random-indexing-v1 has no serving generation");
    };
    StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text("random-indexing-v1".into())),
        StoragePredicate::Eq(Column::new("vectors", "vector_index"), TypedValue::Int(0)),
        StoragePredicate::Eq(Column::new("vectors", "item_id"), TypedValue::Text(item_id.into())),
        StoragePredicate::Eq(Column::new("vectors", "generation"), TypedValue::Int(serving)),
    ])
}
