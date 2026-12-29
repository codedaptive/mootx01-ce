//! Test-only `fixed_drawer`: a LocusKit `Drawer` built without drawing a
//! random UUID, so the unit tests that need a row stay pure (rule 11, S-650).

use locus_kit::drawer::Drawer;
use uuid::Uuid;

/// A drawer row of `lineage` with `id`, `content` and `adjective_bitmap`
/// (its state, sensitivity and exportability bits), built field by field:
/// LocusKit's `Drawer::new` draws a fresh lineage UUID. Every other field is
/// fixed: room `"room"`, added by `"test"`, filed and authored at 0, model
/// `"model"`, not tombstoned, zero bitmaps and no optional values.
pub(crate) fn fixed_drawer(id: &str, content: &str, lineage: Uuid, adjective_bitmap: i64) -> Drawer {
    Drawer {
        id: id.to_owned(),
        lineage_id: lineage,
        content: content.to_owned(),
        parent_node_id: "room".to_owned(),
        source_file: None,
        chunk_index: None,
        added_by: "test".to_owned(),
        filed_at: 0,
        event_time: 0,
        embedding_model_id: "model".to_owned(),
        tombstoned_at: None,
        removed_by_batch: None,
        provenance: 0,
        adjective_bitmap,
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
