//! `drawer`: a drawer at a chosen sensitivity, public or not.

use locus_kit::{adjectives::AdjectiveSensitivity as Sensitivity, drawer::Drawer};
use uuid::Uuid;

pub fn drawer(id: &str, filed_at: i64, subject: &str, content: &str, sensitivity: Sensitivity, public: bool) -> Drawer {
    Drawer {
        id: id.into(),
        lineage_id: Uuid::new_v5(&Uuid::NAMESPACE_OID, id.as_bytes()),
        content: content.into(),
        parent_node_id: "room".into(),
        source_file: None,
        chunk_index: None,
        added_by: "test".into(),
        filed_at,
        event_time: filed_at,
        embedding_model_id: "test-model".into(),
        tombstoned_at: None,
        removed_by_batch: None,
        provenance: 0,
        adjective_bitmap: (sensitivity.raw_value() << 6) | (if public { 32 << 12 } else { 0 }),
        operational_bitmap: 0,
        udc_code: String::new(),
        udc_facets: None,
        wikidata_qid: None,
        wikidata_qids_secondary: None,
        ssc_facts: None,
        subject: Some(subject.into()),
        subject_pipeline_version: None,
        subject_at: None,
    }
}
