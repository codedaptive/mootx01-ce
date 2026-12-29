// codechi:test zit
//! Unit tests of `MetadataFilter`.

use super::*;
use crate::engine::key::VectorRecordKey;

fn key(item_id: &str, model_id: &str) -> VectorRecordKey {
    VectorRecordKey::new(item_id, 0, model_id, "1")
}

#[test]
fn metadata_filter_no_constraints_accepts_any_key() {
    let f = MetadataFilter::default();
    assert!(f.accepts(&key("item-1", "model-a")));
}

#[test]
fn metadata_filter_model_id_constraint() {
    let f = MetadataFilter {
        model_id: Some("model-a".to_string()),
        model_version: None,
    };
    assert!(f.accepts(&key("item-1", "model-a")));
    assert!(!f.accepts(&key("item-1", "model-b")));
}

#[test]
fn metadata_filter_combined_constraints() {
    let f = MetadataFilter {
        model_id: Some("model-a".to_string()),
        model_version: Some("1".to_string()),
    };
    assert!(f.accepts(&key("item-1", "model-a")));
    // model_version mismatch via a key with a different version
    let k = VectorRecordKey::new("item-1", 0, "model-a", "2");
    assert!(!f.accepts(&k));
}
