// Model registry rows and raw `is_active` access shared by the registry
// active-bit tests; the twin of Swift's ModelRegistryRows.swift.

use std::collections::BTreeMap;

use locus_kit::encoder_model_store::{EncoderModelRow, Pooling};
use locus_kit::fact_extractor_model_store::FactExtractorModelRow;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::storage::Storage;
use persistence_kit::types::{Column, TypedValue};

pub const NOW: i64 = 1_700_000_000;

pub fn encoder_row(id: &str, state_bitmap: i64) -> EncoderModelRow {
    EncoderModelRow {
        model_id: id.into(), model_version: "r1".into(), dim: 384, query_prefix: "query".into(),
        doc_prefix: "doc".into(), pooling: Pooling::Mean, tokenizer_hash: "hash".into(), window_words: 60,
        overlap_divisor: 2, max_spans: 32, max_sequence: 512, state_bitmap,
    }
}

pub fn recipe_row(id: &str, state_bitmap: i64) -> FactExtractorModelRow {
    FactExtractorModelRow {
        recipe_id: id.into(), provider_id: "provider".into(), model_id: "model".into(),
        model_version: "r1".into(), schema_version: "schema".into(), extractor_kind: "closure".into(),
        maximum_input_characters: 16384, maximum_facts_per_source: 16, state_bitmap,
    }
}

/// Writes `value` to the `is_active` column of the one row whose `key` is `id`.
pub fn set_stored_bitmap(storage: &dyn Storage, table: &str, key: &str, id: &str, value: i64) {
    let predicate = StoragePredicate::Eq(Column::new(table, key), TypedValue::Text(id.into()));
    let values = BTreeMap::from([("is_active".into(), TypedValue::Int(value))]);
    assert_eq!(storage.row_store().update(table, values, &predicate).unwrap(), 1);
}

/// The raw `is_active` value of the row whose `key` is `id`.
pub fn stored_bitmap(storage: &dyn Storage, table: &str, key: &str, id: &str) -> TypedValue {
    let predicate = StoragePredicate::Eq(Column::new(table, key), TypedValue::Text(id.into()));
    storage.row_store().query(table, Some(&predicate), &[], None, None).unwrap()[0]
        .get("is_active").unwrap().clone()
}
