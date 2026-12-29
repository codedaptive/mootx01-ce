use crate::drawer::Drawer;
use uuid::Uuid;

impl Drawer {
    /// Constructor with the minimum required fields. `lineage_id` is a fresh UUID, so
    /// each new drawer is its own lineage, and `event_time` is set to `filed_at`. Other
    /// fields take their zero values; callers set what they need by assignment.
    pub fn new(
        id: impl Into<String>,
        content: impl Into<String>,
        parent_node_id: impl Into<String>,
        added_by: impl Into<String>,
        filed_at: i64,
        embedding_model_id: impl Into<String>,
    ) -> Self {
        Drawer {
            id: id.into(),
            lineage_id: Uuid::new_v4(),
            content: content.into(),
            parent_node_id: parent_node_id.into(),
            source_file: None,
            chunk_index: None,
            added_by: added_by.into(),
            filed_at,
            // Eager resolution: streaming capture → event_time == filed_at by
            // default. Callers doing bulk historical ingest assign event_time
            // immediately after construction; the estate_verbs capture path
            // always resolves from the CaptureFrame before calling add_drawer.
            event_time: filed_at,
            embedding_model_id: embedding_model_id.into(),
            tombstoned_at: None,
            removed_by_batch: None,
            provenance: 0,
            adjective_bitmap: 0,
            operational_bitmap: 0,
            udc_code: String::new(),
            udc_facets: None,
            wikidata_qid: None,
            wikidata_qids_secondary: None,
            ssc_facts: None,
            subject: None,
            subject_pipeline_version: None,
            subject_at: None,
        }
    }
}
