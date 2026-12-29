use fact_extraction_kit::*;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Mutex;

pub(super) fn conformance() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../Tests/Conformance")
}

pub(super) fn fixture_bytes() -> Vec<u8> {
    std::fs::read(conformance().join("template_adapter_table_v1.json")).unwrap()
}

pub(super) fn fixture() -> Value {
    serde_json::from_slice(&fixture_bytes()).unwrap()
}

pub(super) fn fixture_table() -> TemplateAdapterTable {
    TemplateAdapterTable::from_json(&fixture_bytes()).unwrap()
}

pub(super) fn row(template: &str, adapter: &str, pick: TemplateAdapterPick) -> TemplateAdapterRow {
    TemplateAdapterRow { template: template.into(), adapter_id: Some(adapter.into()), pick }
}

pub(super) fn base_row(template: &str) -> TemplateAdapterRow {
    TemplateAdapterRow { template: template.into(), adapter_id: None, pick: TemplateAdapterPick::Base }
}

pub(super) struct StandInLoader {
    pub(super) load: TemplateAdapterLoad,
    pub(super) asked: Mutex<Vec<String>>,
}

impl TemplateAdapterLoader for StandInLoader {
    fn load(&self, adapter_id: &str) -> TemplateAdapterLoad {
        self.asked.lock().unwrap().push(adapter_id.into());
        self.load.clone()
    }
}
