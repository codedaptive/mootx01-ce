use super::t_encoder_models::T_ENCODER_MODELS;
use super::{EncoderModelRow, EncoderModelStore, Pooling};
use crate::error::LocusKitError;
use persistence_kit::predicate::{OrderClause, OrderDirection, StoragePredicate};
use persistence_kit::types::{Column, TypedValue};
use persistence_kit::{Storage, StorageRow};
use std::sync::Arc;

impl EncoderModelStore {
    /// Wrap an already-opened Storage (the LocusKit schema is opened by the
    /// drawer store; this type issues RowStore operations only).
    pub fn new(storage: Arc<dyn Storage>) -> Self {
        EncoderModelStore { storage }
    }

    /// The active registry row, or `None` when no model is registered or
    /// none is active (lexical-only recall).
    pub fn active(&self) -> Result<Option<EncoderModelRow>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_ENCODER_MODELS,
                Some(&StoragePredicate::BitmaskAll {
                    column: Column::new(T_ENCODER_MODELS, "is_active"),
                    mask: EncoderModelRow::ACTIVE_FLAG,
                }),
                &[OrderClause::new(
                    Column::new(T_ENCODER_MODELS, "model_id"),
                    OrderDirection::Ascending,
                )],
                Some(1),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        rows.first().map(spec_from_row).transpose()
    }

    /// Every registry row, ordered by model id.
    pub fn all(&self) -> Result<Vec<EncoderModelRow>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_ENCODER_MODELS,
                None,
                &[OrderClause::new(
                    Column::new(T_ENCODER_MODELS, "model_id"),
                    OrderDirection::Ascending,
                )],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        rows.iter().map(spec_from_row).collect()
    }
}

fn spec_from_row(row: &StorageRow) -> Result<EncoderModelRow, LocusKitError> {
    let text = |key: &str| -> Result<String, LocusKitError> {
        match row.get(key) {
            Some(TypedValue::Text(s)) => Ok(s.clone()),
            _ => Err(LocusKitError::CorruptStoredValue {
                table: T_ENCODER_MODELS.to_string(),
                column: key.to_string(),
                stored_text: "(null)".to_string(),
            }),
        }
    };
    let int = |key: &str| -> Result<i64, LocusKitError> {
        match row.get(key) {
            Some(TypedValue::Int(v)) => Ok(*v),
            _ => Err(LocusKitError::CorruptStoredValue {
                table: T_ENCODER_MODELS.to_string(),
                column: key.to_string(),
                stored_text: "(null)".to_string(),
            }),
        }
    };
    let pooling_text = text("pooling")?;
    let pooling = Pooling::parse(&pooling_text).ok_or_else(|| LocusKitError::CorruptStoredValue {
        table: T_ENCODER_MODELS.to_string(),
        column: "pooling".to_string(),
        stored_text: pooling_text.clone(),
    })?;
    Ok(EncoderModelRow {
        model_id: text("model_id")?,
        model_version: text("model_version")?,
        dim: int("dim")?,
        query_prefix: text("query_prefix")?,
        doc_prefix: text("doc_prefix")?,
        pooling,
        tokenizer_hash: text("tokenizer_hash")?,
        window_words: int("window_words")?,
        overlap_divisor: int("overlap_divisor")?,
        max_spans: int("max_spans")?,
        max_sequence: int("max_sequence")?,
        state_bitmap: int("is_active")?,
    })
}
