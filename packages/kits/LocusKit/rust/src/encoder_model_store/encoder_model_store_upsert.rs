use super::t_encoder_models::T_ENCODER_MODELS;
use super::{EncoderModelRow, EncoderModelStore};
use crate::error::LocusKitError;
use persistence_kit::types::TypedValue;
use std::collections::BTreeMap;

impl EncoderModelStore {
    /// Insert or replace one registry row keyed by `model_id`. The spec's
    /// `state_bitmap` (the active bit included) is written as given; no
    /// other row is demoted. Use `activate` to switch the
    /// configured model, which is the path that also invalidates the span
    /// index. Validation: non-empty ids, positive dimensions and windows,
    /// `overlap_divisor >= 1`, `max_spans >= 1`.
    pub fn upsert(&self, spec: &EncoderModelRow) -> Result<(), LocusKitError> {
        validate(spec)?;
        let mut values = BTreeMap::new();
        values.insert("model_id".to_string(), TypedValue::Text(spec.model_id.clone()));
        values.insert("model_version".to_string(), TypedValue::Text(spec.model_version.clone()));
        values.insert("dim".to_string(), TypedValue::Int(spec.dim));
        values.insert("query_prefix".to_string(), TypedValue::Text(spec.query_prefix.clone()));
        values.insert("doc_prefix".to_string(), TypedValue::Text(spec.doc_prefix.clone()));
        values.insert("pooling".to_string(), TypedValue::Text(spec.pooling.as_str().to_string()));
        values.insert("tokenizer_hash".to_string(), TypedValue::Text(spec.tokenizer_hash.clone()));
        values.insert("window_words".to_string(), TypedValue::Int(spec.window_words));
        values.insert("overlap_divisor".to_string(), TypedValue::Int(spec.overlap_divisor));
        values.insert("max_spans".to_string(), TypedValue::Int(spec.max_spans));
        values.insert("max_sequence".to_string(), TypedValue::Int(spec.max_sequence));
        values.insert("is_active".to_string(), TypedValue::Int(spec.state_bitmap));
        values.insert("ext".to_string(), TypedValue::Null);
        self.storage
            .row_store()
            .upsert(T_ENCODER_MODELS, values, &["model_id".to_string()])
            .map_err(LocusKitError::Storage)?;
        Ok(())
    }
}

fn validate(spec: &EncoderModelRow) -> Result<(), LocusKitError> {
    let require = |ok: bool, what: &str| -> Result<(), LocusKitError> {
        if ok {
            Ok(())
        } else {
            Err(LocusKitError::InvalidContent(format!("EncoderModelRow: {what}")))
        }
    };
    require(!spec.model_id.is_empty(), "model_id must not be empty")?;
    require(!spec.model_version.is_empty(), "model_version must not be empty")?;
    require(spec.dim > 0, "dim must be positive")?;
    require(spec.window_words > 0, "window_words must be positive")?;
    require(spec.overlap_divisor >= 1, "overlap_divisor must be >= 1")?;
    require(spec.max_spans >= 1, "max_spans must be >= 1")?;
    require(spec.max_sequence > 0, "max_sequence must be positive")
}
