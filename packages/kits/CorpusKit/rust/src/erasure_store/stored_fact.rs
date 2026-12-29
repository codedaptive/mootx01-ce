use super::{erasure_uuid, row_stamp};
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::TypedValue;
use std::collections::BTreeMap;
use substrate_types::hlc::HLC;

pub(super) fn stored_fact(values: &BTreeMap<String, TypedValue>) -> CorpusKitResult<(String, HLC)> {
    let source = match values.get("source_id") {
        Some(TypedValue::Text(source)) => source,
        _ => return Err(CorpusKitError::DecodingFailure("corpus_erasures: source_id is not text".into())),
    };
    let stamp = row_stamp(values).ok_or_else(|| CorpusKitError::DecodingFailure("corpus_erasures: unreadable stored stamp".into()))?;
    let key = erasure_uuid(source, stamp);
    match values.get("id") {
        Some(TypedValue::Uuid(id)) if *id == key => {}
        // Comparing the canonical spelling excludes simple, braced and URN UUID text.
        Some(TypedValue::Text(text)) if text.eq_ignore_ascii_case(&key.hyphenated().to_string()) => {}
        _ => return Err(CorpusKitError::DecodingFailure("corpus_erasures: stored fact key does not match its source and stamp".into())),
    }
    Ok((source.clone(), stamp))
}
