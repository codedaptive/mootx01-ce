// codechi:test rit
use std::sync::Arc;

use fact_extraction_kit::{
    FactExtractionError, FactExtractionRequest, FactExtractionResponse, FactExtractor,
    FactExtractorKind, FactExtractorModelSpec,
};
use locus_kit::{
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_sqlite::SqliteDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
};
use persistence_kit::{sqlite::SqliteStorage, Column, Storage, StoragePredicate as P, TypedValue as V};
use queuekit::QUEUE_KIT_TABLE_NAME;

use super::{stream, Progress};
use crate::{coordinator::EstateCoordinator, test_scratch::ScratchDir};

const NOW: i64 = 1_700_000_000_000;

struct Empty(FactExtractorModelSpec);
impl FactExtractor for Empty {
    fn spec(&self) -> &FactExtractorModelSpec { &self.0 }
    fn extract(&self, request: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
        Ok(FactExtractionResponse { source_digest: request.source_digest.clone(),
            provider_id: self.0.provider_id.clone(), model_id: self.0.model_id.clone(),
            model_version: self.0.model_version.clone(), schema_version: self.0.schema_version.clone(),
            candidates: vec![] })
    }
}

#[test]
fn fact_extraction_run_stamps_caller_now_ordered_by_sequence() {
    let scratch = ScratchDir::new("run-sequence");
    let path = scratch.file("estate.sqlite");
    let store = Arc::new(SqliteDrawerStore::from_path(&path, NOW, None, 5.0).unwrap());
    let mut kit = EstateCoordinator::new();
    let handle = kit.open(store.clone() as Arc<dyn DrawerStore>, OwnerCredentials::new("run-sequence"), 0, 100).unwrap();
    crate::hydration::open_estate_layout(store.storage().unwrap().as_ref()).unwrap();
    kit.permit_fact_extraction_for_testing(&handle, NOW).unwrap();
    let mut ids: Vec<String> = ["First source.", "Second source.", "Third source."].into_iter().map(|text| kit.capture(&handle,
        CaptureFrame::new(text, CaptureChannel::Typed, "facts", LatticeAnchor::udc("000"), "test", "test-v1"), NOW).unwrap().id).collect();
    ids.sort();
    let spec = FactExtractorModelSpec { provider_id: "fixture".into(), model_id: "run-sequence".into(), model_version: "1".into(),
        schema_version: "kgfact-extraction-v1".into(), extractor_kind: FactExtractorKind::SpecializedModel,
        maximum_input_characters: 16000, maximum_facts_per_source: 8 };
    kit.activate_fact_extractor(Arc::new(Empty(spec)), "run-sequence", &handle).unwrap();

    let report = kit.run_fact_extraction_batch(&handle, 32, NOW).unwrap();
    assert_eq!(report.scanned_sources, 3);

    let queue = SqliteStorage::new(store.storage().unwrap().configuration().queue_sibling("queue.sqlite").unwrap()).unwrap();
    let rows = queue.row_store().query(QUEUE_KIT_TABLE_NAME, Some(&P::And(vec![
        P::Eq(Column::new(QUEUE_KIT_TABLE_NAME, "stream_id"), V::Text(stream().0)),
        P::Eq(Column::new(QUEUE_KIT_TABLE_NAME, "status"), V::Text("checkpoint".into())),
    ])), &[], None, None).unwrap();
    assert_eq!(rows.len(), 3);
    for (id, logical_count) in ids.iter().zip([0_i64, 1, 2]) {
        let row = rows.iter().find(|row| match row.get("payload") {
            Some(V::Blob(payload)) => serde_json::from_slice::<Progress>(payload).is_ok_and(|state| &state.source_id == id),
            _ => false,
        }).unwrap_or_else(|| panic!("no checkpoint row for {id}"));
        assert_eq!(row.get("physical_time"), Some(&V::Int(1_700_000_000_000)), "source {id}");
        assert_eq!(row.get("logical_count"), Some(&V::Int(logical_count)), "source {id}");
    }
}
