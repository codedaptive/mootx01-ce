//! VectorRecordKey — the multi-vector primary key.
//!
//! The key carries `(item_id, vector_index, model_id, model_version)`.
//! The `vectors` table's UNIQUE constraint is `(item_id, vector_index,
//! model_id, generation)`: model_version is not part of it, and generation
//! is not part of the key. `vector_index` is 0 for single-vector models and
//! counts token position for multi-vector models (ColBERT, late interaction).
//!
//! `model_version` travels with the key to avoid gratuitous re-fetches —
//! callers that already know the version don't need an extra lookup.
//!
//! Ordering: lexicographic over `(item_id, vector_index, model_id,
//! model_version)`. The engines use it as the FINAL backstop of the
//! search tie-break, after distance and vec_hash (SPEC B-6).

mod vector_record_key_ord;
mod vector_record_key_partial_ord;

/// Key carrying item ID, vector index, model ID and model version.
/// The version travels with the key to avoid an extra lookup.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VectorRecordKey {
    pub item_id: String,
    /// Token / slice index within a multi-vector item. 0 for
    /// single-vector representations (dense, SPLADE).
    pub vector_index: u32,
    pub model_id: String,
    pub model_version: String,
}

impl VectorRecordKey {
    pub fn new(
        item_id: impl Into<String>,
        vector_index: u32,
        model_id: impl Into<String>,
        model_version: impl Into<String>,
    ) -> Self {
        VectorRecordKey {
            item_id: item_id.into(),
            vector_index,
            model_id: model_id.into(),
            model_version: model_version.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_equal_when_all_fields_match() {
        let a = VectorRecordKey::new("item-1", 0, "model-a", "1.0");
        let b = VectorRecordKey::new("item-1", 0, "model-a", "1.0");
        assert_eq!(a, b);
    }

    #[test]
    fn ordering_is_lexicographic_item_id_first() {
        let a = VectorRecordKey::new("alpha", 0, "m", "1");
        let b = VectorRecordKey::new("beta", 0, "m", "1");
        assert!(a < b);
    }

    #[test]
    fn ordering_tiebreaks_by_vector_index() {
        let a = VectorRecordKey::new("item", 0, "m", "1");
        let b = VectorRecordKey::new("item", 1, "m", "1");
        assert!(a < b);
    }
}
